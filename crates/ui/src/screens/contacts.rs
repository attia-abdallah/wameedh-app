//! P7.04 Contacts (PC 291:37192, phone 291:40587, and the states beside them in 291:37190):
//! the people the club meets and the organisations that help, in groups. PC: the list with
//! the picked one beside it; phone: the list. The ⋯ beside Add has Groups (the app admin's)
//! and the exports of what is shown.
//!
//! A contact itself, its page on a phone and its sheets are in `contact_page` (P7.05),
//! adding and changing one in `contact_form` (P7.06).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::{Book, Entry, GroupTitle, Kind, Manage, ManagedGroup, Reader};

use crate::app::Ui;
use crate::controls::menu::{MANY_SEP, plain, split_many};
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    Sheet, SkeletonCard, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::contact_form::{ContactForm, media_team};
use crate::screens::contact_page::{Acts, ContactBody, ContactGone, ContactSheets, Doing};
use crate::screens::past_years::initials;
use crate::screens::people::{builtin_name, title_name};
use crate::screens::public_profile::spaced_phone;
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::{Load, load_error};

pub type BookState = Load<Book>;

/// "Who can write" holds this instead of titles when whoever writes contacts may.
const ANYONE: &str = "anyone";

/// What the list shows; it stays while another page is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub kind: RwSignal<Kind>,
    pub query: RwSignal<String>,
    /// A group's id, empty for all.
    pub group: RwSignal<String>,
    pub picked: RwSignal<Option<String>>,
    /// On a phone, the contacts Back returns to, before the list.
    pub trail: RwSignal<Vec<String>>,
    /// The picked one was just saved.
    pub saved: RwSignal<bool>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            kind: RwSignal::new(Kind::Person),
            query: RwSignal::new(String::new()),
            group: RwSignal::new(String::new()),
            picked: RwSignal::new(None),
            trail: RwSignal::new(Vec::new()),
            saved: RwSignal::new(false),
        }
    }
    pub fn clear(&self) {
        self.show(Kind::Person, None);
    }
    /// Opens one, whatever was searched.
    fn show(&self, kind: Kind, picked: Option<String>) {
        self.query.set(String::new());
        self.group.set(String::new());
        self.kind.set(kind);
        self.pick(picked);
    }
    /// Opens one from the list, or closes it.
    pub fn pick(&self, picked: Option<String>) {
        self.trail.set(Vec::new());
        self.saved.set(false);
        self.picked.set(picked);
    }
    /// From one contact to another: on a phone Back returns to the first.
    fn go(&self, phone: bool, kind: Kind, id: String) {
        if phone {
            self.trail.update(|t| t.extend(self.picked.get_untracked()));
            self.saved.set(false);
            self.picked.set(Some(id));
        } else {
            self.show(kind, Some(id));
        }
    }
    pub fn back(&self) {
        let mut before = None;
        self.trail.update(|t| before = t.pop());
        self.saved.set(false);
        self.picked.set(before);
    }
    /// Opens this one so the list has it: what was searched stays when it does.
    pub fn land(&self, book: &Book, id: &str) {
        let Some(e) = book.entries.iter().find(|e| e.id == id) else {
            self.pick(Some(id.into()));
            return;
        };
        let here = self.kind.get_untracked() == e.kind
            && untrack(|| shown(book, e.kind, &self.group.get(), &self.query.get()))
                .iter()
                .any(|x| x.id == id);
        if !here {
            self.show(e.kind, Some(id.into()));
        } else if self.picked.with_untracked(|p| p.as_deref() != Some(id)) {
            self.pick(Some(id.into()));
        }
    }
}

/// The groups' list and the form of one, for the app admin.
#[derive(Clone, Copy)]
pub struct Groups {
    pub list: RwSignal<bool>,
    pub form: RwSignal<bool>,
    /// Being changed; no id for a new one.
    pub editing: RwSignal<ManagedGroup>,
    pub name: RwSignal<String>,
    pub read: RwSignal<String>,
    pub write: RwSignal<String>,
    pub saving: RwSignal<bool>,
    /// Save was pressed without a name.
    pub no_name: RwSignal<bool>,
    /// The code of a save that failed.
    pub failed: RwSignal<Option<String>>,
    /// Hidden, and deleted once their time to undo is over.
    pub deleted: RwSignal<Vec<ManagedGroup>>,
    pub delete_failed: RwSignal<Option<String>>,
}

impl Groups {
    pub fn new() -> Self {
        Self {
            list: RwSignal::new(false),
            form: RwSignal::new(false),
            editing: RwSignal::new(ManagedGroup::default()),
            name: RwSignal::new(String::new()),
            read: RwSignal::new(String::new()),
            write: RwSignal::new(String::new()),
            saving: RwSignal::new(false),
            no_name: RwSignal::new(false),
            failed: RwSignal::new(None),
            deleted: RwSignal::new(Vec::new()),
            delete_failed: RwSignal::new(None),
        }
    }
    pub fn close(&self) {
        self.list.set(false);
        self.form.set(false);
    }
    /// From the form to the list it was opened from.
    pub fn back(&self) {
        self.form.set(false);
        self.list.set(true);
    }
    fn open(&self, lang: Lang, g: ManagedGroup) {
        self.name
            .set(group_name(lang, g.builtin.as_deref(), &g.name));
        self.read.set(g.read.join(MANY_SEP));
        let mut write = g.write.clone();
        if g.write_all {
            write.insert(0, ANYONE.into());
        }
        self.write.set(write.join(MANY_SEP));
        self.no_name.set(false);
        self.failed.set(None);
        self.editing.set(g);
        self.list.set(false);
        self.form.set(true);
    }
    /// What the form says. A name shown translated and left as it was stays the group's own,
    /// so the other languages keep theirs.
    fn written(&self, lang: Lang) -> ManagedGroup {
        let was = self.editing.get_untracked();
        let name = self.name.get_untracked().trim().to_string();
        let mut write = split_many(&self.write.get_untracked());
        let write_all = write.iter().any(|w| w == ANYONE);
        write.retain(|w| w != ANYONE);
        ManagedGroup {
            name: if name == group_name(lang, was.builtin.as_deref(), &was.name) {
                was.name.clone()
            } else {
                name
            },
            write_all,
            read: split_many(&self.read.get_untracked()),
            write,
            ..was
        }
    }
}

pub(crate) fn group_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    builtin_name(lang, "ct-group", builtin, name)
}

pub(crate) fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// The parts there are, with commas.
pub(crate) fn joined(lang: Lang, parts: &[Option<&str>]) -> String {
    let parts: Vec<_> = parts.iter().flatten().copied().collect();
    parts.join(comma(lang))
}

/// A number or an address keeps its order inside Arabic.
pub(crate) fn ltr(s: &str) -> String {
    format!("\u{2066}{s}\u{2069}")
}

/// "D-500" stays on one line.
pub(crate) fn whole(code: &str) -> String {
    code.replace('-', "-\u{2060}")
}

pub(crate) fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Two letters; in Arabic one, the first of the name itself ("أ. د. مراد" is م).
fn letters(name: &str) -> String {
    let name = name.replace(',', " ");
    let first = name
        .split_whitespace()
        .find(|w| !w.ends_with('.'))
        .and_then(|w| w.chars().next());
    match first {
        Some(c) if ('\u{600}'..='\u{6ff}').contains(&c) => c.to_string(),
        _ => initials(&name),
    }
}

/// "Mon 7 Dec", with the year when it isn't this one.
pub(crate) fn day(lang: Lang, iso: &str, this_year: i32) -> String {
    match Day::parse(iso) {
        Some(d) if d.year == this_year => d.short_with_weekday(lang),
        Some(d) => d.format_with_weekday(lang),
        None => iso.to_string(),
    }
}

/// Under the name in the list: where a person works and what they do; the last thing an
/// organisation gave or did with us (its page has every year).
fn line(lang: Lang, e: &Entry) -> String {
    if e.kind == Kind::Person {
        return joined(lang, &[e.organisation_name.as_deref(), e.role.as_deref()]);
    }
    match e.years.first() {
        None => t(lang, "ct-not-yet", None),
        Some(y) if y.what.contains(&y.year.to_string()) => y.what.clone(),
        Some(y) => format!("{} {}", y.what, y.year),
    }
}

/// Every word is somewhere in what the entry says.
fn matches(e: &Entry, words: &[String]) -> bool {
    let said = [
        Some(&e.name),
        e.role.as_ref(),
        e.organisation_name.as_ref(),
        e.phone.as_ref(),
        e.email.as_ref(),
        e.met.as_ref(),
        e.speciality.as_ref(),
        e.interests.as_ref(),
        e.about.as_ref(),
        e.how.as_ref(),
    ];
    let mut all: Vec<String> = said.into_iter().flatten().map(|s| plain(s)).collect();
    all.extend(e.years.iter().map(|y| plain(&y.what)));
    all.extend(e.notes.iter().map(|n| plain(&n.body)));
    // "0661234567" finds "0661 23 45 67".
    all.extend(e.phone.iter().map(|p| p.replace(' ', "")));
    words.iter().all(|w| all.iter().any(|s| s.contains(w)))
}

/// Those of this view, group and search.
fn shown(book: &Book, kind: Kind, group: &str, query: &str) -> Vec<Entry> {
    let words: Vec<String> = plain(query).split_whitespace().map(String::from).collect();
    book.entries
        .iter()
        .filter(|e| e.kind == kind)
        .filter(|e| group.is_empty() || e.groups.iter().any(|g| g == group))
        .filter(|e| matches(e, &words))
        .cloned()
        .collect()
}

pub(crate) fn groups_of(lang: Lang, book: &Book, e: &Entry) -> Vec<String> {
    e.groups
        .iter()
        .filter_map(|id| book.groups.iter().find(|g| g.id == *id))
        .map(|g| group_name(lang, g.builtin.as_deref(), &g.name))
        .collect()
}

/// A company that gives (Sponsoring), rather than one we do things with.
pub(crate) fn is_sponsoring(book: &Book, groups: &[String]) -> bool {
    groups.iter().any(|id| {
        book.groups
            .iter()
            .any(|g| g.id == *id && g.builtin.as_deref() == Some("sponsoring"))
    })
}

/// "Read and write: Sponsoring", "Read: Learning department. Write: anyone who writes
/// contacts"; nothing when nobody has it.
fn who_has(lang: Lang, g: &ManagedGroup, titles: &[GroupTitle]) -> String {
    let names = |ids: &[String]| {
        titles
            .iter()
            .filter(|x| ids.contains(&x.id))
            .map(|x| title_name(lang, x.builtin.as_deref(), &x.name))
            .collect::<Vec<_>>()
            .join(comma(lang))
    };
    let (read, write) = (names(&g.read), names(&g.write));
    let mut a = FluentArgs::new();
    a.set("read", read.clone());
    a.set("write", write.clone());
    let key = match (read.is_empty(), write.is_empty(), g.write_all) {
        (true, _, true) => "ct-has-anyone",
        (false, _, true) => "ct-has-read-anyone",
        (true, true, false) => return String::new(),
        (false, false, false) if read == write => "ct-has-both",
        (false, false, false) => "ct-has-each",
        (false, true, false) => "ct-has-read",
        (true, false, false) => "ct-has-write",
    };
    t(lang, key, Some(&a))
}

/// What can be ticked in the export of the people, and of the organisations; the name is
/// always there.
const PEOPLE_PARTS: [&str; 11] = [
    "ct-organisation",
    "ct-role",
    "ct-phone",
    "ct-email",
    "ct-groups",
    "ct-met",
    "ct-speciality",
    "ct-interests",
    "ct-notes",
    "ct-added-by",
    "ct-h-added-on",
];
const ORG_PARTS: [&str; 7] = [
    "ct-h-about",
    "ct-h-years",
    "ct-groups",
    "ct-h-how",
    "ct-notes",
    "ct-added-by",
    "ct-h-added-on",
];

/// What is shown, as a list with the columns ticked.
fn table(c: &Chosen, book: &Book, kind: Kind, group: &str, rows: &[&Entry]) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let lang = c.lang;
    let some = |v: &Option<String>| v.clone().unwrap_or_default();
    let years = |e: &Entry| {
        let y = e.years.iter().map(|y| format!("{}: {}", y.year, y.what));
        y.collect::<Vec<_>>().join("\n")
    };
    let notes = |e: &Entry| {
        let n = e.notes.iter().map(|n| match &n.by {
            Some(by) => format!("{by}: {}", n.body),
            None => n.body.clone(),
        });
        n.collect::<Vec<_>>().join("\n")
    };
    let phone = |e: &Entry| e.phone.as_deref().map(spaced_phone).unwrap_or_default();
    let groups = |e: &Entry| groups_of(lang, book, e).join(comma(lang));
    let added = |e: &Entry| match Day::parse(&e.added_on) {
        Some(d) if c.pdf => d.format(lang),
        _ => e.added_on.clone(),
    };
    let group = book
        .groups
        .iter()
        .find(|g| g.id == group)
        .map(|g| group_name(lang, g.builtin.as_deref(), &g.name));
    let line = |view: &str| {
        joined(
            lang,
            &[Some(t(lang, view, None).as_str()), group.as_deref()],
        )
    };
    if kind == Kind::Person {
        let columns: [Column<Entry>; 12] = [
            ("ct-name", 1.6, Name, &|e| e.name.clone()),
            ("ct-organisation", 1.5, Plain, &|e| {
                some(&e.organisation_name)
            }),
            ("ct-role", 1.5, Plain, &|e| capital(&some(&e.role))),
            ("ct-phone", 1.1, Plain, &phone),
            ("ct-email", 1.9, Plain, &|e| some(&e.email)),
            ("ct-groups", 1.3, Plain, &groups),
            ("ct-met", 1.3, Plain, &|e| some(&e.met)),
            ("ct-speciality", 1.3, Plain, &|e| some(&e.speciality)),
            ("ct-interests", 1.3, Plain, &|e| some(&e.interests)),
            ("ct-notes", 2.0, Plain, &notes),
            ("ct-added-by", 1.2, Plain, &|e| some(&e.added_by)),
            ("ct-h-added-on", 1.1, Plain, &added),
        ];
        return list_table(
            c,
            "tool-contacts",
            line("ct-people"),
            "ct-name",
            rows,
            &columns,
        );
    }
    let columns: [Column<Entry>; 8] = [
        ("ct-name", 1.6, Name, &|e| e.name.clone()),
        ("ct-h-about", 2.2, Plain, &|e| some(&e.about)),
        ("ct-h-years", 2.2, Plain, &years),
        ("ct-groups", 1.3, Plain, &groups),
        ("ct-h-how", 1.5, Plain, &|e| some(&e.how)),
        ("ct-notes", 2.0, Plain, &notes),
        ("ct-added-by", 1.2, Plain, &|e| some(&e.added_by)),
        ("ct-h-added-on", 1.1, Plain, &added),
    ];
    let line = line("ct-organisations");
    list_table(c, "tool-contacts", line, "ct-name", rows, &columns)
}

/// Without a connection: that it is, and when the shown copy was read ("09:40").
pub(crate) fn offline_line(lang: Lang, loaded_at: Option<String>) -> impl IntoView {
    let text = match loaded_at.filter(|at| !at.is_empty()) {
        Some(at) => {
            let mut a = FluentArgs::new();
            a.set("time", at);
            t(lang, "people-offline", Some(&a))
        }
        None => t(lang, "offline-web", None),
    };
    view! {
        <p class="offline-message t-label-regular" role="status">
            <IconView icon=Icon::Offline size=18 />
            <span>{text}</span>
        </p>
    }
}

/// `load_error`, which says it is the connection when it is.
pub(crate) fn not_loaded(lang: Lang, title: &str, code: String, on_retry: Callback<()>) -> AnyView {
    if code != "D-503" {
        return load_error(lang, title, code, on_retry);
    }
    let mut a = FluentArgs::new();
    a.set("code", whole(&code));
    let again = t(lang, "me-retry", None);
    view! {
        <StateBlock icon=Icon::Alert title=t(lang, title, None) body=t(lang, "pp-error-body", Some(&a))
            action=Box::new(move || view! {
                <Button label=again kind=ButtonKind::Secondary on_click=on_retry />
            }.into_any()) />
    }
    .into_any()
}

#[component]
pub(crate) fn Avatar(name: String, #[prop(optional)] class: &'static str) -> impl IntoView {
    view! {
        <span class=format!("past-avatar ct-avatar t-caption {class}") aria-hidden="true">{letters(&name)}</span>
    }
}

/// One in the list. Without `on_open` there is nowhere to go yet.
#[component]
pub(crate) fn EntryRow(
    entry: Entry,
    this_year: i32,
    #[prop(into)] on: Signal<bool>,
    on_open: Option<Callback<Entry>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let under = line(lang, &entry);
    let org = entry.kind == Kind::Organisation;
    let inside = view! {
        <Avatar name=entry.name.clone() />
        <span class="row-text">
            <span class="ct-row-name t-body-strong">{entry.name.clone()}</span>
            {(!under.is_empty()).then(|| view! { <span class="ct-row-line t-caption"><bdi>{under}</bdi></span> })}
        </span>
        {(entry.kind == Kind::Person).then(|| view! {
            <span class="ct-row-date t-caption">{day(lang, &entry.added_on, this_year)}</span>
        })}
    };
    match on_open {
        Some(open) => view! {
            <button type="button" class="ct-row" class:ct-row-org=org class:ct-row-on=move || on.get()
                aria-current=move || on.get().then_some("true")
                on:click=move |_| open.run(entry.clone())>{inside}</button>
        }
        .into_any(),
        None => view! { <div class="ct-row" class:ct-row-org=org>{inside}</div> }.into_any(),
    }
}

#[component]
pub fn Contacts(
    #[prop(into)] state: Signal<BookState>,
    look: Look,
    groups: Groups,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// When the shown copy was read, "09:40"; none when it is from now.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    on_save: Callback<ManagedGroup>,
    on_delete: Callback<ManagedGroup>,
    doing: Doing,
    acts: Acts,
    /// A club ticket (P7.12).
    #[prop(optional_no_strip)]
    on_ticket: Option<Callback<String>>,
    /// The tickets about the contact open, by id and title.
    #[prop(optional, into)]
    tickets: Signal<Vec<(String, String)>>,
    /// The options open (debug page only).
    #[prop(optional)]
    options_open: bool,
    /// A contact's own options open (debug page only).
    #[prop(optional)]
    contact_options_open: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let this_year = js_sys::Date::new_0().get_full_year() as i32;
    let Look {
        kind,
        query,
        group,
        picked,
        ..
    } = look;
    let form = doing.form;
    let options = RwSignal::new(options_open);

    let book = Memo::new(move |_| match state.get() {
        BookState::Ready(b) => Some(b),
        _ => None,
    });
    let rows = Memo::new(move |_| {
        book.with(|b| {
            b.as_ref()
                .map(|b| shown(b, kind.get(), &group.get(), &query.get()))
                .unwrap_or_default()
        })
    });
    let some = Memo::new(move |_| {
        book.with(|b| {
            b.as_ref()
                .is_some_and(|b| b.entries.iter().any(|e| e.kind == kind.get()))
        })
    });
    let admin = Memo::new(move |_| book.with(|b| b.as_ref().is_some_and(|b| b.manage.is_some())));
    // A group that is gone filters nothing.
    Effect::new(move |_| {
        let id = group.get();
        let known = book.with(|b| {
            b.as_ref()
                .is_none_or(|b| b.groups.iter().any(|g| g.id == id))
        });
        let going = groups.deleted.with(|d| d.iter().any(|g| g.id == id));
        if !id.is_empty() && (!known || going) {
            group.set(String::new());
        }
    });
    let blocked = move || matches!(state.get(), BookState::Error(c) if c == "A-403");
    let can_add = move || {
        let writes = book.with(|b| {
            b.as_ref()
                .is_none_or(|b| b.groups.iter().any(|g| g.write) || b.manage.is_some())
        });
        (writes && !blocked()).then(|| {
            Callback::new(move |_: ()| {
                book.with_untracked(|b| {
                    form.add(b.as_ref(), kind.get_untracked(), &group.get_untracked())
                })
            })
        })
    };

    // On a page: what always fits. The rest waits to be ticked.
    let people_form = ExportForm::new("contacts", &PEOPLE_PARTS).without(&[
        "ct-met",
        "ct-speciality",
        "ct-interests",
        "ct-notes",
        "ct-added-by",
        "ct-h-added-on",
    ]);
    let orgs_form = ExportForm::new("organisations", &ORG_PARTS).without(&[
        "ct-h-how",
        "ct-notes",
        "ct-added-by",
        "ct-h-added-on",
    ]);
    let export_of = move |of: Kind, form: ExportForm, count: &'static str| {
        let listed = Signal::derive(move || {
            if kind.get() == of {
                rows.get()
            } else {
                Vec::new()
            }
        });
        let row = |lang: Lang, e: &Entry| ExportRow {
            id: e.id.clone(),
            title: e.name.clone(),
            line: capital(&joined(
                lang,
                &[e.role.as_deref(), e.organisation_name.as_deref()],
            )),
        };
        export_list(form, listed, count, row, move |c, rows| {
            book.with_untracked(|b| match b {
                Some(b) => table(c, b, of, &group.get_untracked(), rows),
                None => pdf::Table::default(),
            })
        })
    };

    // The ⋯: Groups for the app admin, Export when there is something to export.
    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        let row = |v: &str, k: &str| (v.to_string(), t(lang, k, None));
        let mut all = Vec::new();
        if admin.get() && !offline.get() {
            all.push(row("groups", "ct-groups"));
        }
        if !rows.with(Vec::is_empty) {
            all.push(row("export", "xp-export"));
        }
        all
    });
    let choose = Callback::new(move |v: String| {
        if v == "groups" {
            groups.list.set(true);
            return;
        }
        match kind.get_untracked() {
            Kind::Person => people_form.start(String::new()),
            Kind::Organisation => orgs_form.start(String::new()),
        }
    });
    let more = move || {
        let any = Memo::new(move |_| !choices.with(Vec::is_empty));
        view! {
            <Show when=move || any.get()>
                <span class="menu-anchor wo-more ct-more">
                    <IconButton icon=Icon::More label=tr("ct-options")
                        on_click=Callback::new(move |_| options.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("tool-contacts") value=RwSignal::new(String::new()) open=options
                        phone=Signal::stored(phone) options=choices on_pick=choose />
                </span>
            </Show>
        }
    };

    let views = move || {
        let view = move |k: Kind, label: &'static str| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (kind.get() == k).to_string()
                    on:click=move |_| if kind.get_untracked() != k { look.show(k, None) }>{tr(label)}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("tool-contacts")>
                {view(Kind::Person, "ct-people")}
                {view(Kind::Organisation, "ct-organisations")}
            </div>
        }
    };

    let offline_note = move || {
        offline
            .get()
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };

    // The last group deleted, with Undo; or that it wasn't.
    let note =
        move || {
            let lang = ui.lang.get();
            let mut a = FluentArgs::new();
            if let Some(code) = groups.delete_failed.get() {
                a.set("code", code);
                return Some(view! {
                <p class="form-message form-message-error t-label-regular ct-note" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(lang, "ct-group-not-deleted", Some(&a))}</span>
                </p>
            }
            .into_any());
            }
            let last = groups.deleted.with(|d| d.last().cloned())?;
            a.set(
                "name",
                group_name(lang, last.builtin.as_deref(), &last.name),
            );
            Some(view! {
            <p class="form-message form-message-success t-label-regular ct-note" role="status">
                <IconView icon=Icon::Check size=18 />
                <span>
                    {t(lang, "ct-group-deleted", Some(&a))}
                    " "
                    <button type="button" class="link-button t-label"
                        on:click=move |_| groups.deleted.update(|d| d.retain(|g| g.id != last.id))>
                        {t(lang, "settings-undo", None)}
                    </button>
                </span>
            </p>
        }
        .into_any())
        };
    // While the groups are open the sheet says it, once.
    let page_note = move || (!groups.list.get()).then(note);

    let open_row = Callback::new(move |e: Entry| {
        // On PC the picked one again closes the pane; with the form open it comes back.
        let again = !phone
            && !form.open.get_untracked()
            && picked.with_untracked(|p| p.as_ref() == Some(&e.id));
        form.open.set(false);
        look.pick((!again).then_some(e.id));
    });
    let filters = move || {
        let choices = Signal::derive(move || {
            let lang = ui.lang.get();
            let gone = groups.deleted.get();
            let mut all = vec![SelectOption {
                value: String::new(),
                label: t(lang, "choice-all", None),
            }];
            book.with(|b| {
                all.extend(
                    b.iter()
                        .flat_map(|b| &b.groups)
                        .filter(|g| !gone.iter().any(|x| x.id == g.id))
                        .map(|g| SelectOption {
                            value: g.id.clone(),
                            label: group_name(lang, g.builtin.as_deref(), &g.name),
                        }),
                )
            });
            all
        });
        view! {
            <TextField label=tr("ct-search") value=query kind="search" autocomplete="off" />
            <Select label=tr("ct-group") options=choices value=group />
            <Show when=move || book.with(|b| b.as_ref().is_some_and(|b| b.limited))>
                <p class="ct-limited t-caption">{tr("ct-limited")}</p>
            </Show>
        }
    };
    let nobody = move || {
        let lang = ui.lang.get();
        let q = query.get().trim().to_string();
        let text = if q.is_empty() {
            t(lang, "ct-none-group", None)
        } else {
            let mut a = FluentArgs::new();
            a.set("q", q);
            t(lang, "ct-none", Some(&a))
        };
        view! { <p class="ct-none t-body" role="status">{text}</p> }
    };
    let ready = Memo::new(move |_| book.with(Option::is_some));
    let list = ViewFn::from(move || {
        if ready.get() {
            return view! {
                <Show when=move || some.get() fallback=move || view! {
                    <StateBlock icon=Icon::Workshop title=tr("ct-empty") body=tr("ct-empty-body")
                        action=Box::new(move || (move || can_add().map(|add| view! {
                            <Button label=tr("ct-add") kind=ButtonKind::Secondary disabled=offline on_click=add />
                        })).into_any()) />
                }>
                    {filters}
                    <Show when=move || !rows.with(Vec::is_empty) fallback=nobody>
                        <div class="ct-rows">
                            {move || {
                                ui.lang.track();
                                rows.get().into_iter().map(|e| {
                                    let id = e.id.clone();
                                    let on = Signal::derive(move || !phone && !form.open.get() && picked.with(|p| p.as_ref() == Some(&id)));
                                    view! { <EntryRow entry=e this_year=this_year on=on on_open=Some(open_row) /> }
                                }).collect_view()
                            }}
                        </div>
                    </Show>
                </Show>
            }
            .into_any();
        }
        let lang = ui.lang.get();
        match state.get() {
            BookState::Error(c) if c == "A-403" => view! {
                <StateBlock icon=Icon::Lock title=tr("ct-blocked") body=whole(&t(lang, "people-blocked-body", None)) />
            }
            .into_any(),
            BookState::Error(code) => not_loaded(lang, "ct-error", code, on_retry),
            _ => view! {
                <div class="ct-loading" role="status" aria-label=tr("ct-loading")>
                    {(0..if phone { 6 } else { 7 }).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
        }
    });
    let list = StoredValue::new(list);
    let list = move || list.with_value(|l| l.run());

    let one = move |e: Entry| {
        book.get().map(|b| {
            view! {
                <ContactBody entry=e book=b this_year=this_year doing=doing phone=phone offline=offline
                    saved=look.saved on_ticket=on_ticket tickets=tickets options_open=contact_options_open
                    on_file=acts.on_file on_go=Callback::new(move |(k, id)| look.go(phone, k, id)) />
            }
        })
    };
    // The picked one, or that it isn't there; nothing while the book is read.
    let open_one = Memo::new(move |_| {
        let id = picked.get()?;
        book.with(|b| Some(b.as_ref()?.entries.iter().find(|e| e.id == id).cloned()))
    });
    let titles = Signal::derive(move || {
        book.with(|b| b.as_ref().map(|b| b.titles.clone()).unwrap_or_default())
    });
    let the_form = move || {
        view! {
            <ContactForm form=form book=book picker=doing.picker phone=phone offline=offline
                on_save=acts.on_save on_file=acts.on_send />
        }
    };
    let gone = move || view! { <ContactGone on_back=Callback::new(move |_| look.back()) /> };
    let close = move || view! { <PanelClose on_close=Callback::new(move |_| look.pick(None)) /> };
    let pane = move || {
        if form.open.get() {
            return Some(view! { <Inspector>{the_form()}</Inspector> }.into_any());
        }
        ui.lang.track();
        match open_one.get()? {
            None => Some(view! { <Inspector>{close()} {gone()}</Inspector> }.into_any()),
            // One the search or the group hides has no row to be beside.
            Some(e) => rows
                .with(|r| r.iter().any(|x| x.id == e.id))
                .then(|| view! { <Inspector>{close()} {one(e)}</Inspector> }.into_any()),
        }
    };
    // On a phone, a contact's page: its nav, and the contact, its bars or what went wrong.
    let page = move || {
        ui.lang.track();
        match open_one.get() {
            Some(Some(e)) => one(e).into_any(),
            Some(None) => gone().into_any(),
            None => match state.get() {
                BookState::Error(_) => list(),
                _ => view! {
                    <div class="ct-pane ct-loading-one" role="status" aria-label=tr("ct-loading")>
                        <SkeletonCard />
                        {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
                    </div>
                }
                .into_any(),
            },
        }
    };
    let sheets = view! {
        <GroupsSheet groups=groups
            manage=Signal::derive(move || book.with(|b| b.as_ref().and_then(|b| b.manage.clone())).unwrap_or_default())
            note=Callback::new(move |_| note().into_any()) />
        <GroupForm groups=groups
            titles=Signal::derive(move || book.with(|b| b.as_ref().and_then(|b| b.manage.clone())).unwrap_or_default().titles)
            on_save=on_save on_delete=on_delete />
        <ContactSheets doing=doing acts=acts titles=titles />
        {export_of(Kind::Person, people_form, "xp-people")}
        {export_of(Kind::Organisation, orgs_form, "xp-orgs")}
    };

    if phone {
        view! {
            <div class="ct ct-phone">
                {move || {
                    let back = Callback::new(move |_| {
                        if form.open.get_untracked() {
                            form.open.set(false);
                        } else {
                            look.back();
                        }
                    });
                    if form.open.get() || picked.with(Option::is_some) {
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                            </div>
                            <div class="ct-page">
                                {move || if form.open.get() {
                                    the_form().into_any()
                                } else {
                                    view! { {offline_note} {page} }.into_any()
                                }}
                            </div>
                        }
                        .into_any();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            <span class="ct-nav-end">
                                {move || can_add().map(|add| view! {
                                    <Button label=tr("ct-add") kind=ButtonKind::Quiet disabled=offline on_click=add />
                                })}
                                {more}
                            </span>
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{tr("tool-contacts")}</h1>
                            {offline_note}
                            {page_note}
                            <Show when=move || !blocked()>{views}</Show>
                            {list}
                        </div>
                    }
                    .into_any()
                }}
                {sheets}
            </div>
        }
        .into_any()
    } else {
        view! {
            <div class="ct pc-main" on:click=move |ev| if on_empty(&ev) && !form.open.get_untracked() { look.pick(None) }>
                <section class="list-pane ct-list">
                    <div class="ct-head">
                        <h1 class="t-title">{tr("tool-contacts")}</h1>
                        // The form has its own Save: one primary at a time.
                        {move || can_add().filter(|_| !form.open.get()).map(|add| view! {
                            <Button label=tr("ct-add") disabled=offline on_click=add />
                        })}
                        {more}
                    </div>
                    // With the form open, it says so itself.
                    {move || (!form.open.get()).then(offline_note)}
                    {page_note}
                    <Show when=move || !blocked()>{views}</Show>
                    {list}
                </section>
                {pane}
                {sheets}
            </div>
        }
        .into_any()
    }
}

/// Groups (PC 361:79257): each with who reads and writes it, and one more.
#[component]
fn GroupsSheet(
    groups: Groups,
    #[prop(into)] manage: Signal<Manage>,
    note: Callback<(), AnyView>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let rows = move || {
        let lang = ui.lang.get();
        let Manage {
            groups: all,
            titles,
        } = manage.get();
        let gone = groups.deleted.get();
        let rows = all
            .into_iter()
            .filter(|g| !gone.iter().any(|x| x.id == g.id))
            .map(|g| {
                let title = group_name(lang, g.builtin.as_deref(), &g.name);
                let who = who_has(lang, &g, &titles);
                let open = Callback::new(move |_| groups.open(ui.lang.get_untracked(), g.clone()));
                if who.is_empty() {
                    view! { <ListRow title=title end=RowEnd::Chevron on_click=open /> }.into_any()
                } else {
                    view! { <ListRow title=title caption=who end=RowEnd::Chevron on_click=open /> }
                        .into_any()
                }
            })
            .collect::<Vec<_>>();
        (!rows.is_empty()).then(|| view! { <ListCard>{rows}</ListCard> })
    };
    view! {
        <Sheet open=groups.list title=tr("ct-groups") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("mu-done") on_click=Callback::new(move |_| groups.list.set(false)) />
            }.into_any())>
            <div class="ct-sheet">
                {move || note.run(())}
                {rows}
                <Button label=tr("ct-add-group") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| groups.open(ui.lang.get_untracked(), ManagedGroup::default())) />
            </div>
        </Sheet>
    }
}

/// A group (PC 945:76280), or a new one (945:76630 without a name).
#[component]
fn GroupForm(
    groups: Groups,
    #[prop(into)] titles: Signal<Vec<GroupTitle>>,
    on_save: Callback<ManagedGroup>,
    on_delete: Callback<ManagedGroup>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let new = Memo::new(move |_| groups.editing.with(|g| g.id.is_empty()));
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        groups.editing.with(|g| match g.id.is_empty() {
            true => t(lang, "ct-add-group", None),
            false => group_name(lang, g.builtin.as_deref(), &g.name),
        })
    });
    // Typing again takes the message under the name away.
    Effect::new(move |was: Option<String>| {
        let now = groups.name.get();
        if was.is_some_and(|w| w != now) {
            groups.no_name.set(false);
            groups
                .failed
                .update(|f| *f = f.take().filter(|c| c != "D-409"));
        }
        now
    });
    let error = Signal::derive(move || {
        let lang = ui.lang.get();
        if groups.no_name.get() {
            return Some(t(lang, "ct-group-no-name", None));
        }
        groups.failed.get().filter(|c| c == "D-409").map(|_| {
            let mut a = FluentArgs::new();
            a.set("name", groups.name.get().trim().to_string());
            t(lang, "ct-group-taken", Some(&a))
        })
    });
    let names = move |lang: Lang| -> Vec<SelectOption> {
        titles.with(|all| {
            all.iter()
                .map(|x| SelectOption {
                    value: x.id.clone(),
                    label: title_name(lang, x.builtin.as_deref(), &x.name),
                })
                .collect()
        })
    };
    let readers = Signal::derive(move || names(ui.lang.get()));
    let writers = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all = names(lang);
        all.insert(
            0,
            SelectOption {
                value: ANYONE.into(),
                label: t(lang, "ct-anyone", None),
            },
        );
        all
    });
    let save = Callback::new(move |_| {
        if groups.name.with_untracked(|n| n.trim().is_empty()) {
            groups.no_name.set(true);
            return;
        }
        on_save.run(groups.written(ui.lang.get_untracked()));
    });
    let failed = move || {
        let code = groups.failed.get().filter(|c| c != "D-409")?;
        let mut a = FluentArgs::new();
        a.set("code", whole(&code));
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), "ct-group-failed", Some(&a))}</span>
            </p>
        })
    };
    view! {
        <Sheet open=groups.form title=title form=true wide=true
            actions=Box::new(move || view! {
                <Show when=move || !new.get()>
                    <span class="ct-delete">
                        <Button label=tr("ct-delete-group") kind=ButtonKind::Quiet disabled=groups.saving
                            on_click=Callback::new(move |_| on_delete.run(groups.editing.get_untracked())) />
                    </span>
                </Show>
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=groups.saving
                    on_click=Callback::new(move |_| groups.back()) />
                <Button label=tr("profile-save") busy=groups.saving on_click=save />
            }.into_any())>
            <div class="ct-sheet">
                {failed}
                <TextField label=tr("ct-name") value=groups.name error=error autocomplete="off" />
                <Select label=tr("ct-can-read") options=readers value=groups.read many=true />
                <Select label=tr("ct-can-write") options=writers value=groups.write many=true />
            </div>
        </Sheet>
    }
}

/// The book Figma draws, in English and Arabic (French keeps the English names).
fn sample(lang: Lang) -> Book {
    let ar = lang == Lang::Ar;
    let n = |en: &str, arabic: &str| if ar { arabic } else { en }.to_string();
    let person = |id: &str, name: String, org: String, role: String, on: &str, group: &str| Entry {
        id: id.into(),
        name,
        organisation_name: Some(org),
        role: Some(role),
        added_on: on.into(),
        groups: vec![group.into()],
        edit: true,
        ..Entry::default()
    };
    let company = |id: &str, name: &str, group: &str, years: Vec<(i32, String)>| Entry {
        id: id.into(),
        kind: Kind::Organisation,
        name: name.into(),
        added_on: "2026-11-02".into(),
        groups: vec![group.into()],
        years: years
            .into_iter()
            .map(|(year, what)| wameedh_supa::contacts::Year {
                year,
                what,
                ticket: (year == 2026).then(|| "t1".to_string()),
            })
            .collect(),
        edit: true,
        ..Entry::default()
    };
    let note = |by: String, on: &str, body: String| wameedh_supa::contacts::Note {
        by: Some(by),
        on: on.into(),
        body,
        ..Default::default()
    };
    let reader = |id: &str, name: String, title: &str, builtin: &str| Reader {
        id: id.into(),
        name,
        title: Some(title.into()),
        builtin: Some(builtin.into()),
        everyone: false,
    };
    let yasmine = n("Yasmine Kaci", "ياسمين قاسي");
    let abdallah = n("Abdallah Attia", "عبد الله عطية");
    let samir = Entry {
        organisation: Some("brandt".into()),
        phone: Some("0661234567".into()),
        email: Some("s.haddad@brandt.dz".into()),
        met: Some(n(
            "Job fair at IGEE, Mon 7 Dec",
            "معرض التوظيف في IGEE، الإثنين 7 ديسمبر",
        )),
        speciality: Some(n("Industrial electronics", "الإلكترونيك الصناعي")),
        interests: Some(n("Hiring interns, robotics", "توظيف المتربصين، الروبوتات")),
        added_by: Some(yasmine.clone()),
        groups: vec!["sponsoring".into(), "relations".into()],
        notes: vec![
            note(
                yasmine,
                "2026-12-07",
                n(
                    "Gives components rather than money. Wants a visit to the club room before saying yes.",
                    "يقدّم مكونات بدل المال. يريد زيارة قاعة النادي قبل أن يوافق.",
                ),
            ),
            note(
                abdallah.clone(),
                "2026-12-08",
                n(
                    "Met again at the Sétif expo. Ask for the same contact next year: likes students who build things.",
                    "التقينا مجددًا في معرض سطيف. نطلب جهة الاتصال نفسها العام المقبل؛ الاهتمام كبير بالطلبة الذين يصنعون الأشياء.",
                ),
            ),
        ],
        shared: vec![
            reader("abdallah", abdallah, "President", "president"),
            reader(
                "rami",
                n("Rami Ziani", "رامي زياني"),
                "Media team",
                "media_team",
            ),
        ],
        ..person(
            "samir",
            n("Samir Haddad", "سمير حداد"),
            "Brandt Algérie".into(),
            n("partnerships", "الشراكات"),
            "2026-12-07",
            "sponsoring",
        )
    };
    let lina = Entry {
        organisation: Some("usthb".into()),
        ..person(
            "lina",
            n("Lina Saadi", "لينا سعدي"),
            n("Robotics club, USTHB", "نادي الروبوتات، USTHB"),
            n("president 2026", "رئيسة 2026"),
            "2026-12-07",
            "relations",
        )
    };
    let title = |id: &str, name: &str, builtin: Option<&str>| GroupTitle {
        id: id.into(),
        name: name.into(),
        builtin: builtin.map(Into::into),
    };
    let managed =
        |id: &str, name: &str, builtin: &str, all: bool, read: &str, write: &[&str]| ManagedGroup {
            id: id.into(),
            name: name.into(),
            builtin: Some(builtin.into()),
            write_all: all,
            read: vec![read.into()],
            write: write.iter().map(|w| w.to_string()).collect(),
        };
    let all = vec![
        managed("sponsoring", "Sponsoring", "sponsoring", false, "s", &["s"]),
        managed(
            "relations",
            "External relations",
            "external_relations",
            false,
            "x",
            &["x"],
        ),
        managed("speakers", "Speakers", "speakers", true, "l", &[]),
        managed("engineers", "Engineers", "engineers", false, "p", &[]),
    ];
    Book {
        limited: false,
        titles: vec![
            title("media", "Media team", Some("media_team")),
            title("l", "Learning department", Some("learning")),
        ],
        groups: all
            .iter()
            .map(|g| wameedh_supa::contacts::Group {
                id: g.id.clone(),
                name: g.name.clone(),
                builtin: g.builtin.clone(),
                read: true,
                write: true,
                own: false,
            })
            .collect(),
        entries: vec![
            samir,
            person(
                "karima",
                n("Karima Ouadah", "كريمة واضح"),
                "Condor Electronics".into(),
                n("HR", "الموارد البشرية"),
                "2026-11-26",
                "sponsoring",
            ),
            person(
                "mourad",
                n("Pr. Mourad Benali", "أ. د. مراد بن علي"),
                "IGEE".into(),
                n(
                    "Head of the electronics department",
                    "رئيس قسم الإلكترونيك",
                ),
                "2026-11-17",
                "speakers",
            ),
            person(
                "hichem",
                n("Hichem Laib", "هشام لعيب"),
                n("Sonatrach, Boumerdès", "Sonatrach، بومرداس"),
                n("engineer", "مهندس"),
                "2026-11-07",
                "sponsoring",
            ),
            person(
                "nadia",
                n("Nadia Zerrouki", "نادية زروقي"),
                "Startup Algeria".into(),
                n("mentor", "مرافِقة"),
                "2026-10-25",
                "relations",
            ),
            person(
                "walid",
                n("Walid Mekki", "وليد مكي"),
                n("Alumni 2019", "خريج 2019"),
                "Huawei Algérie".into(),
                "2026-10-21",
                "sponsoring",
            ),
            Entry {
                about: Some("Home appliances and electronics, Sétif. Gives components more easily than money.".into()),
                how: Some("2025: Yasmine sent the deck, then a visit to A103 with the robot demo. They signed after the visit.".into()),
                ..company(
                    "brandt",
                    "Brandt Algérie",
                    "sponsoring",
                    vec![
                        (2026, "Sensors and small motors, list in progress".into()),
                        (2025, "40 000 DA for Hack It 2025".into()),
                    ],
                )
            },
            company("condor", "Condor Electronics", "sponsoring", vec![(2025, "Visit".into())]),
            company("sonatrach", "Sonatrach", "sponsoring", vec![]),
            company(
                "huawei",
                "Huawei Algérie",
                "sponsoring",
                vec![(2025, "2 trainers for Hack It 2025".into())],
            ),
            Entry {
                about: Some("The robotics club of USTHB, Bab Ezzouar. Shares a stand with us at fairs.".into()),
                how: Some("Their president changes every October. Write to the club email first, then meet at their room, B12.".into()),
                ..company(
                    "usthb",
                    "Robotics club, USTHB",
                    "relations",
                    vec![
                        (2026, "Line follower race, planned for March".into()),
                        (2025, "Hack It 2025, run together".into()),
                    ],
                )
            },
            lina,
        ],
        manage: Some(Manage {
            groups: all,
            titles: vec![
                title("s", "Sponsoring", Some("sponsoring")),
                title("x", "External relations", Some("external_relations")),
                title("l", "Learning department", Some("learning")),
                title("p", &n("Projects department", "قسم المشاريع"), None),
            ],
        }),
    }
}

/// `#contacts-<state>`: Figma's people and organisations. `one`: `#contact-<state>`, a
/// contact's page and its form.
#[component]
pub fn ContactsPreview(state: String, #[prop(optional)] one: bool) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let mut book = sample(lang);
    let look = Look::new();
    let groups = Groups::new();
    let is = |s: &str| !one && state == s;
    let doing = Doing::new();
    // Lina is drawn in her club's pane only.
    if !is("club") {
        book.entries.retain(|e| e.id != "lina");
    }
    match state.as_str() {
        _ if one => show_one(lang, &mut book, look, doing, &state),
        "organisations" => look.show(Kind::Organisation, Some("brandt".into())),
        "club" => look.show(Kind::Organisation, Some("usthb".into())),
        "writer" => {
            book.entries
                .retain(|e| matches!(e.id.as_str(), "samir" | "hichem"));
            book.limited = true;
            book.manage = None;
            look.group.set("sponsoring".into());
            look.picked.set(pc.then(|| "samir".into()));
        }
        "none" => look.query.set("Mobilis".into()),
        "empty" => {
            book.entries.clear();
            book.manage = None;
        }
        "loading" | "error" | "blocked" => {}
        _ => look.picked.set(pc.then(|| "samir".into())),
    }
    if !pc && !one {
        look.picked.set(None);
    }
    if is("group") {
        look.group.set("sponsoring".into());
    }
    let manage = book.manage.clone().unwrap_or_default();
    let speakers = manage.groups.get(2).cloned().unwrap_or_default();
    match state.as_str() {
        _ if one => {}
        "groups" => groups.list.set(true),
        "deleted" => {
            groups.list.set(true);
            groups.deleted.set(vec![speakers]);
        }
        "edit" | "failed" => groups.open(lang, speakers),
        "noname" => groups.open(lang, ManagedGroup::default()),
        "taken" => {
            groups.open(
                lang,
                ManagedGroup {
                    name: group_name(lang, Some("sponsoring"), "Sponsoring"),
                    ..ManagedGroup::default()
                },
            );
        }
        _ => {}
    }
    // After the form's own effect has seen its name once.
    let (no_name, failed) = (
        is("noname"),
        match state.as_str() {
            _ if one => None,
            "taken" => Some("D-409".to_string()),
            "failed" => Some("D-500".to_string()),
            _ => None,
        },
    );
    set_timeout(
        move || {
            groups.no_name.set(no_name);
            groups.failed.set(failed);
        },
        std::time::Duration::from_millis(50),
    );
    let offline = matches!(state.as_str(), "offline" | "formoffline");
    let own_options = one && state == "options";
    let options_open = is("options");
    let shown = match state.as_str() {
        "loading" => BookState::Loading,
        "error" => BookState::Error("D-503".into()),
        "blocked" => BookState::Error("A-403".into()),
        _ => BookState::Ready(book),
    };
    let nothing = Callback::new(|_: ()| ());
    let group = Callback::new(|_: ManagedGroup| ());
    let sample_ticket = if ui.lang.get_untracked() == Lang::Ar {
        "قائمة المكونات لـ Brandt Algérie"
    } else {
        "Components list for Brandt Algérie"
    };
    let screen = view! {
        <Contacts state=Signal::stored(shown) look=look groups=groups phone=!pc offline=offline
            loaded_at=Signal::stored(offline.then(|| "09:40".to_string()))
            on_retry=nothing on_back=nothing on_save=group on_delete=group
            doing=doing acts=Acts {
                on_save: nothing,
                on_share: Callback::new(|_| ()),
                on_note: nothing,
                on_delete: nothing,
                on_send: Callback::new(|_| ()),
                on_file: Callback::new(|_| ()),
            }
            on_ticket=Some(Callback::new(|_: String| ())) tickets=Signal::stored(vec![(
                "t1".to_string(),
                sample_ticket.to_string(),
            )])
            options_open=options_open contact_options_open=own_options />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics, Tool::Contacts])
            selected=RwSignal::new("contacts")>
            {screen}
        </PcShell>
    }
    .into_any()
}

/// Debug addresses: opens the Groups box and types a name nobody has, `added` picks it.
fn write_group(lang: Lang, added: bool) {
    use wasm_bindgen::JsCast;
    let one = |at: &str| document().query_selector(at).ok().flatten();
    let press = move |at: &str| {
        if let Some(e) = one(at).and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
            e.click();
        }
    };
    let later = |ms: u64, f: Box<dyn Fn()>| set_timeout(f, std::time::Duration::from_millis(ms));
    later(100, Box::new(move || press(".ct-form .field-select")));
    later(
        300,
        Box::new(move || {
            let field = one(".menu-search, .sheet .menu-search");
            if let Some(i) = field.and_then(|e| e.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                i.set_value(match lang {
                    Lang::Ar => "الخريجون",
                    _ => "Alumni",
                });
                if let Ok(typed) = web_sys::Event::new("input") {
                    let _ = i.dispatch_event(&typed);
                }
            }
        }),
    );
    if added {
        later(400, Box::new(move || press(".menu-row-add")));
    }
}

/// A contact's page or its form, in the state asked for.
fn show_one(lang: Lang, book: &mut Book, look: Look, doing: Doing, state: &str) {
    use wameedh_supa::contacts::{Part, PartKind};
    let samir = book.entries[0].clone();
    let failed = || Some("D-500".to_string());
    match state {
        "full" | "options" | "offline" | "loading" | "error" => {}
        "saved" => {
            look.picked.set(Some("samir".into()));
            look.saved.set(true);
            return;
        }
        "long" => {
            let e = &mut book.entries[0];
            e.name = "Abdelkader Benmoussa-Belkacemi".into();
            e.role = Some(
                "Head of partnerships, corporate social responsibility and university relations"
                    .into(),
            );
            e.organisation_name = Some("Brandt Algérie, Sétif".into());
        }
        "readonly" => book.entries[0].edit = false,
        "company" => {
            look.show(Kind::Organisation, Some("brandt".into()));
            return;
        }
        "shared" => doing.readers(&samir),
        "delete" => doing.delete(&samir),
        "notdeleted" => {
            doing.delete(&samir);
            doing.delete_failed.set(failed());
        }
        "filenotopened" | "deletefiles" => {
            let ar = lang == Lang::Ar;
            let e = &mut book.entries[0];
            e.parts.push(Part {
                kind: PartKind::File,
                label: if ar {
                    "الاتفاقية"
                } else {
                    "The agreement"
                }
                .into(),
                value: "agreement-2026.pdf".into(),
                file: Some("agreement".into()),
                size: Some(2_400_000),
                choices: Vec::new(),
            });
            if state == "deletefiles" {
                doing.delete(e);
            } else {
                doing
                    .file_failed
                    .set(Some(("agreement".into(), "D-503".into())));
            }
        }
        "note" => doing.add_note(&samir),
        "notenotsaved" => {
            doing.add_note(&samir);
            doing.note.set(samir.notes[0].body.clone());
            doing.note_failed.set(failed());
        }
        "gone" => {
            look.picked.set(Some("nobody".into()));
            return;
        }
        "sharetitle" => {
            doing.share(&samir);
            doing.picker.show_title(lang);
        }
        "sharedtitle" => {
            let e = &mut book.entries[0];
            e.shared.truncate(1);
            e.shared.push(media_team());
            doing.readers(e);
        }
        "find" | "notshared" => {
            doing.share(&samir);
            if state == "notshared" {
                doing.picker.failed.set(failed());
            } else {
                doing.picker.show_found(lang);
            }
        }
        _ => {
            let (book, state) = (book.clone(), state.to_string());
            doing.form.show_state(lang, &book, &state);
            if state.starts_with("group") {
                write_group(lang, state == "groupadded");
            }
            if state == "sharewith" {
                doing.picker.start(Vec::new());
                doing.picker.show_found(lang);
            }
            return;
        }
    }
    look.picked.set(Some("samir".into()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_of_a_name() {
        assert_eq!(letters("Samir Haddad"), "SH");
        assert_eq!(letters("Robotics club, USTHB"), "RC");
        assert_eq!(letters("Sonatrach"), "S");
        assert_eq!(letters("أ. د. مراد بن علي"), "م");
        assert_eq!(letters(""), "");
    }

    #[test]
    fn the_line_under_a_name() {
        let b = sample(Lang::En);
        let of = |id: &str| line(Lang::En, b.entries.iter().find(|e| e.id == id).unwrap());
        assert_eq!(of("samir"), "Brandt Algérie, partnerships");
        assert_eq!(of("sonatrach"), "Not yet");
        // The year isn't said twice.
        assert_eq!(of("huawei"), "2 trainers for Hack It 2025");
        assert_eq!(of("condor"), "Visit 2025");
        // Only the last year.
        assert_eq!(
            of("brandt"),
            "Sensors and small motors, list in progress 2026"
        );
    }

    #[test]
    fn search_and_groups() {
        let b = sample(Lang::En);
        let ids = |k: Kind, g: &str, q: &str| -> Vec<String> {
            shown(&b, k, g, q).into_iter().map(|e| e.id).collect()
        };
        assert_eq!(ids(Kind::Person, "", "BRANDT algerie"), ["samir"]);
        assert_eq!(ids(Kind::Person, "", "0661234567"), ["samir"]);
        assert_eq!(ids(Kind::Organisation, "", "setif"), ["brandt"]);
        assert_eq!(ids(Kind::Person, "speakers", ""), ["mourad"]);
        assert!(ids(Kind::Person, "", "Mobilis").is_empty());
    }

    #[test]
    fn back_returns_to_the_contact_before() {
        Owner::new().with(|| {
            let b = sample(Lang::En);
            let look = Look::new();
            look.group.set("sponsoring".into());
            look.pick(Some("samir".into()));
            look.go(true, Kind::Organisation, "brandt".into());
            assert_eq!(look.picked.get_untracked().as_deref(), Some("brandt"));
            look.back();
            assert_eq!(look.picked.get_untracked().as_deref(), Some("samir"));
            look.back();
            assert_eq!(look.picked.get_untracked(), None);
            // Landing on one the list shows keeps the group; on another it opens its list.
            look.land(&b, "karima");
            assert_eq!(look.group.get_untracked(), "sponsoring");
            look.land(&b, "usthb");
            assert_eq!(look.group.get_untracked(), "");
            assert_eq!(look.kind.get_untracked(), Kind::Organisation);
        });
    }

    #[test]
    fn who_has_a_group() {
        let m = sample(Lang::En).manage.unwrap();
        let said: Vec<_> = m
            .groups
            .iter()
            .map(|g| who_has(Lang::En, g, &m.titles).replace(['\u{2068}', '\u{2069}'], ""))
            .collect();
        assert_eq!(said[0], "Read and write: Sponsoring");
        assert_eq!(
            said[2],
            "Read: Learning department. Write: anyone who writes contacts"
        );
        assert_eq!(said[3], "Read: Projects department");
        assert_eq!(who_has(Lang::En, &ManagedGroup::default(), &m.titles), "");
    }

    #[test]
    fn a_day_of_another_year_says_so() {
        assert_eq!(day(Lang::En, "2026-12-07", 2026), "Mon 7 Dec");
        assert_eq!(day(Lang::En, "2025-12-07", 2026), "Sun 7 Dec 2025");
    }

    #[test]
    fn every_column_has_its_cells() {
        let b = sample(Lang::En);
        for kind in [Kind::Person, Kind::Organisation] {
            let rows = shown(&b, kind, "", "");
            let rows: Vec<_> = rows.iter().collect();
            let parts: &[&'static str] = match kind {
                Kind::Person => &PEOPLE_PARTS,
                Kind::Organisation => &ORG_PARTS,
            };
            let all = table(&Chosen::sample(parts), &b, kind, "", &rows);
            assert_eq!(all.heads.len(), parts.len() + 1);
            assert!(all.rows.iter().all(|c| c.len() == all.heads.len()));
            assert_eq!(
                table(&Chosen::sample(&[]), &b, kind, "", &rows).heads.len(),
                1
            );
        }
    }
}
