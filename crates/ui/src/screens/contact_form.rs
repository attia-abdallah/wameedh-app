//! P7.06 Add an entry (phone 291:41492 to 291:42220, PC 291:42421 to 291:44046) and changing
//! one: a person or an organisation. Only the name and a group are asked for (R78, R118);
//! everything else comes from Add a part and can be taken off again. On PC it takes the
//! place of the pane beside the list. What was typed stays when the form is left with Back
//! or by opening another contact, until it is saved, cancelled or another form is started.
//!
//! The sheet that picks who a contact is shared with (291:41997) is here too: a contact's
//! own page (P7.05) opens the same one.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::contacts::{Book, Entry, GroupTitle, Kind, Part, PartKind, Reader, Year};

use crate::app::Ui;
use crate::controls::menu::{MANY_SEP, OwnChoice, plain, split_many};
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption, Sheet,
    TextArea, TextField, UploadRow, UploadState, stopped, too_large,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{Avatar, comma, day, group_name, is_sponsoring, whole};
use crate::screens::no_posts::Finder;
use crate::screens::people::title_name;
use crate::screens::public_profile::spaced_phone;
use crate::shared::own_field::{KINDS, OwnAnswer, OwnKind, OwnValue, kind_key};

/// What Add a part adds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Organisation,
    Role,
    Phone,
    Email,
    Met,
    Speciality,
    Interests,
    About,
    Years,
    How,
    File,
    /// A field of the writer's own, of this kind.
    Own(PartKind),
}

/// The writer's own fields come after everything else.
const OWN: [What; 6] = [
    What::Own(KINDS[0]),
    What::Own(KINDS[1]),
    What::Own(KINDS[2]),
    What::Own(KINDS[3]),
    What::Own(KINDS[4]),
    What::Own(KINDS[5]),
];

impl What {
    fn of(kind: Kind) -> &'static [What] {
        use What::*;
        match kind {
            Kind::Person => &[
                Organisation,
                Role,
                Phone,
                Email,
                Met,
                Speciality,
                Interests,
                File,
            ],
            Kind::Organisation => &[About, Years, How, Phone, Email, File],
        }
    }
    /// The writer's own parts, as many as they want.
    fn part(self) -> Option<PartKind> {
        match self {
            What::File => Some(PartKind::File),
            What::Own(kind) => Some(kind),
            _ => None,
        }
    }
    /// Its words; `gives`: a sponsor's.
    fn key(self, gives: bool) -> &'static str {
        match self {
            What::Organisation => "ct-organisation",
            What::Role => "ct-role",
            What::Phone => "ct-phone",
            What::Email => "ct-email",
            What::Met => "ct-met",
            What::Speciality => "ct-speciality",
            What::Interests => "ct-interests",
            What::About => "ct-about",
            What::Years if gives => "ct-gave",
            What::Years => "ct-together",
            What::How if gives => "ct-yes",
            What::How => "ct-ask",
            What::File => "ct-a-file",
            What::Own(kind) => kind_key(kind),
        }
    }
}

/// The biggest file a contact takes, in MB; the server holds to it too.
const FILE_MB: u32 = 25;

/// A part's file: on its way to the club's Drive, there, or why it isn't.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sent {
    pub id: Option<String>,
    pub size: u64,
    /// Sent so far, 0 to 100.
    pub going: Option<u8>,
    /// The code of what went wrong.
    pub failed: Option<String>,
}

/// The file of a part, on its way: where it says so.
pub type Sending = (RwSignal<Sent>, web_sys::File);

#[derive(Debug, Clone, Copy, PartialEq)]
struct Row {
    key: u32,
    what: What,
    /// What a part of the writer's own is.
    label: RwSignal<String>,
    /// A file's name, for a file.
    value: RwSignal<String>,
    /// What a field of the writer's own says.
    says: Option<OwnValue>,
    sent: RwSignal<Sent>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct YearRow {
    key: u32,
    year: RwSignal<String>,
    what: RwSignal<String>,
}

/// A note this person wrote before.
#[derive(Debug, Clone, PartialEq)]
struct MyNote {
    id: String,
    on: String,
    body: RwSignal<String>,
}

/// A contact as the form says it, and this person's notes on it: `(id, text)`, a new one
/// without an id.
pub type Written = (Entry, Vec<(Option<String>, String)>);

#[derive(Clone, Copy)]
pub struct Form {
    pub open: RwSignal<bool>,
    /// The contact being changed; empty for a new one.
    id: RwSignal<String>,
    /// Its name when it was opened, for the title.
    called: RwSignal<String>,
    /// What it said when it was opened: changed since, leaving and coming back finds it as
    /// it was; else it is read again. None when nothing is being written.
    before: RwSignal<Option<Written>>,
    kind: RwSignal<Kind>,
    name: RwSignal<String>,
    /// Groups' ids, joined.
    groups: RwSignal<String>,
    /// Names of groups written here, made with the contact; `groups` has them after `NEW`.
    made: RwSignal<Vec<String>>,
    /// Groups it is in where this person doesn't write: they stay.
    kept: RwSignal<Vec<String>>,
    rows: RwSignal<Vec<Row>>,
    years: RwSignal<Vec<YearRow>>,
    my_notes: RwSignal<Vec<MyNote>>,
    note: RwSignal<String>,
    pub shared: RwSignal<Vec<Reader>>,
    /// Save was pressed: what is wrong shows until it's right.
    tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    /// The code of a save that failed.
    pub failed: RwSignal<Option<String>>,
    parts_open: RwSignal<bool>,
    /// Files sent or taken off since the last save: those no contact has go to the trash.
    pub loose: RwSignal<Vec<String>>,
    next: StoredValue<u32>,
    /// Where it was made: its rows live as long as it does, not as long as what is drawn.
    owner: StoredValue<Option<Owner>>,
}

/// What is wrong with an email, as the key that says it.
fn email_wrong(v: &str) -> Option<&'static str> {
    let v = v.trim();
    if v.is_empty() {
        return None;
    }
    let Some((before, after)) = v.split_once('@') else {
        return Some("ct-email-whole");
    };
    if before.is_empty()
        || after.is_empty()
        || after.contains('@')
        || v.contains(char::is_whitespace)
    {
        return Some("ct-email-whole");
    }
    match after.rsplit_once('.') {
        Some((host, end)) if !host.is_empty() && end.chars().count() >= 2 => None,
        _ => Some("ct-email-ending"),
    }
}

fn year_of(v: &str) -> Option<i32> {
    v.trim().parse().ok().filter(|y| (1990..=2100).contains(y))
}

impl Form {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            id: RwSignal::new(String::new()),
            called: RwSignal::new(String::new()),
            before: RwSignal::new(None),
            kind: RwSignal::new(Kind::Person),
            name: RwSignal::new(String::new()),
            groups: RwSignal::new(String::new()),
            kept: RwSignal::new(Vec::new()),
            rows: RwSignal::new(Vec::new()),
            years: RwSignal::new(Vec::new()),
            my_notes: RwSignal::new(Vec::new()),
            note: RwSignal::new(String::new()),
            shared: RwSignal::new(Vec::new()),
            made: RwSignal::new(Vec::new()),
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            parts_open: RwSignal::new(false),
            loose: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn key(&self) -> u32 {
        self.next.update_value(|n| *n += 1);
        self.next.get_value()
    }

    fn text(&self, v: &str) -> RwSignal<String> {
        self.signal(v.to_string())
    }

    fn signal<T: Send + Sync + 'static>(&self, v: T) -> RwSignal<T> {
        let new = || RwSignal::new(v);
        match self.owner.get_value() {
            Some(o) => o.with(new),
            None => new(),
        }
    }

    fn row(&self, what: What, label: &str, value: &str) {
        self.file(what, label, value, Sent::default());
    }

    fn file(&self, what: What, label: &str, value: &str, sent: Sent) {
        let row = Row {
            key: self.key(),
            what,
            label: self.text(label),
            value: self.text(value),
            says: None,
            sent: self.signal(sent),
        };
        self.rows.update(|r| r.push(row));
    }

    fn own(&self, kind: PartKind, label: &str, value: &str, choices: &[String]) {
        let make = || OwnValue::new(kind, value, choices);
        let row = Row {
            key: self.key(),
            what: What::Own(kind),
            label: self.text(label),
            value: self.text(""),
            says: Some(match self.owner.get_value() {
                Some(o) => o.with(make),
                None => make(),
            }),
            sent: self.signal(Sent::default()),
        };
        self.rows.update(|r| r.push(row));
    }

    fn year(&self, year: &str, what: &str) {
        let row = YearRow {
            key: self.key(),
            year: self.text(year),
            what: self.text(what),
        };
        self.years.update(|y| y.push(row));
    }

    fn fill(&self, e: &Entry) {
        self.id.set(e.id.clone());
        self.called.set(e.name.clone());
        self.kind.set(e.kind);
        self.name.set(e.name.clone());
        self.rows.set(Vec::new());
        self.years.set(Vec::new());
        self.my_notes.set(
            e.notes
                .iter()
                .filter(|n| n.mine)
                .map(|n| MyNote {
                    id: n.id.clone(),
                    on: n.on.clone(),
                    body: self.text(&n.body),
                })
                .collect(),
        );
        self.note.set(String::new());
        let phone = e.phone.as_deref().map(spaced_phone);
        self.shared.set(e.shared.clone());
        self.made.set(Vec::new());
        self.tried.set(false);
        self.failed.set(None);
        let said = [
            (What::Organisation, &e.organisation_name),
            (What::Role, &e.role),
            (What::About, &e.about),
            (What::Phone, &phone),
            (What::Email, &e.email),
            (What::Met, &e.met),
            (What::Speciality, &e.speciality),
            (What::Interests, &e.interests),
        ];
        for (what, v) in said {
            if let Some(v) = v {
                self.row(what, "", v);
            }
        }
        if !e.years.is_empty() {
            self.row(What::Years, "", "");
            for y in &e.years {
                self.year(&y.year.to_string(), &y.what);
            }
        }
        if let Some(how) = &e.how {
            self.row(What::How, "", how);
        }
        for p in &e.parts {
            if p.kind != PartKind::File {
                self.own(p.kind, &p.label, &p.value, &p.choices);
                continue;
            }
            let sent = Sent {
                id: p.file.clone(),
                size: p.size.unwrap_or_default(),
                ..Sent::default()
            };
            self.file(What::File, &p.label, &p.value, sent);
        }
    }

    /// A new one, of the kind and in the group the list shows; else in their department's
    /// groups, else in the first they write in.
    pub fn add(&self, book: Option<&Book>, kind: Kind, group: &str) {
        self.open.set(true);
        if self.keeps("") {
            return;
        }
        self.fill(&Entry {
            kind,
            ..Entry::default()
        });
        self.kept.set(Vec::new());
        let writes: Vec<_> = book
            .into_iter()
            .flat_map(|b| &b.groups)
            .filter(|g| g.write)
            .collect();
        let first: Vec<_> = if let Some(g) = writes.iter().find(|g| g.id == group) {
            vec![g.id.clone()]
        } else if writes.iter().any(|g| g.own) {
            writes
                .iter()
                .filter(|g| g.own)
                .map(|g| g.id.clone())
                .collect()
        } else {
            writes.first().map(|g| g.id.clone()).into_iter().collect()
        };
        self.groups.set(first.join(MANY_SEP));
        self.before.set(Some(self.written()));
    }

    pub fn edit(&self, book: &Book, e: &Entry) {
        self.open.set(true);
        if self.keeps(&e.id) {
            return;
        }
        self.fill(e);
        let writes = |id: &String| book.groups.iter().any(|g| g.id == *id && g.write);
        let (own, kept): (Vec<_>, Vec<_>) = e.groups.iter().cloned().partition(writes);
        self.groups.set(own.join(MANY_SEP));
        self.kept.set(kept);
        self.before.set(Some(self.written()));
    }

    /// Cancelled or saved: nothing of it is kept.
    pub fn end(&self) {
        self.open.set(false);
        self.before.set(None);
        self.failed.set(None);
    }

    /// This contact's form was left half written.
    fn keeps(&self, id: &str) -> bool {
        let going = || {
            untrack(|| {
                self.rows
                    .with(|r| r.iter().any(|r| r.sent.with(|s| s.going.is_some())))
            })
        };
        self.id.with_untracked(|i| i == id)
            && self
                .before
                .with_untracked(|b| b.as_ref().is_some_and(|b| *b != self.written() || going()))
    }

    /// The form being written still has this file.
    pub fn has(&self, sent: RwSignal<Sent>) -> bool {
        self.before.with_untracked(Option::is_some)
            && self
                .rows
                .with_untracked(|r| r.iter().any(|r| r.sent == sent))
    }

    /// The files to clear away once the form is over: `None` while it is being written.
    pub fn left_over(&self) -> Option<Vec<String>> {
        let (over, ids) = (self.before.with(Option::is_none), self.loose.get());
        (over && !ids.is_empty()).then_some(ids)
    }

    fn fits(&self, what: What) -> bool {
        matches!(what, What::Own(_)) || What::of(self.kind.get()).contains(&what)
    }

    /// What is wrong with a year being written; one with nothing in it is left out.
    fn year_wrong(y: &YearRow) -> (Option<&'static str>, Option<&'static str>) {
        let (year, what) = (y.year.get(), y.what.get());
        if year.trim().is_empty() && what.trim().is_empty() {
            return (None, None);
        }
        (
            year_of(&year).is_none().then_some("ct-year-wrong"),
            what.trim().is_empty().then_some("ct-year-what"),
        )
    }

    fn no_group(&self, writes: bool) -> bool {
        writes && self.groups.with(|g| split_many(g).is_empty()) && self.kept.with(|k| k.is_empty())
    }

    /// Everything that must be is there; `writes`: there are groups to choose from.
    fn right(&self, writes: bool) -> bool {
        let rows = self.rows.get();
        let emails = rows
            .iter()
            .filter(|r| r.what == What::Email && self.fits(r.what))
            .all(|r| r.value.with(|v| email_wrong(v).is_none()));
        // One on its way or refused isn't there yet: it is waited for, or taken off.
        let files = rows
            .iter()
            .filter(|r| r.what == What::File && self.fits(r.what))
            .all(|r| {
                r.sent
                    .with(|s| s.going.is_none() && (s.failed.is_none() || s.id.is_some()))
            });
        let years = !rows
            .iter()
            .any(|r| r.what == What::Years && self.fits(r.what))
            || self
                .years
                .get()
                .iter()
                .all(|y| Self::year_wrong(y) == (None, None));
        self.name.with(|n| !n.trim().is_empty())
            && !self.no_group(writes)
            && emails
            && years
            && files
    }

    /// The contact as written, and this person's notes on it.
    pub fn written(&self) -> Written {
        untrack(|| {
            let (new, groups): (Vec<_>, Vec<_>) = self
                .groups
                .with(|g| split_many(g))
                .into_iter()
                .partition(|g| g.starts_with(NEW));
            let mut e = Entry {
                id: self.id.get(),
                kind: self.kind.get(),
                name: self.name.get().trim().into(),
                groups,
                new_groups: new.iter().map(|g| g[NEW.len()..].into()).collect(),
                shared: self.shared.get(),
                ..Entry::default()
            };
            e.groups.extend(self.kept.get());
            for r in self.rows.get().into_iter().filter(|r| self.fits(r.what)) {
                if let Some(says) = r.says {
                    let value = says.value();
                    if !value.is_empty() {
                        e.parts.push(Part {
                            kind: says.kind.get(),
                            label: r.label.get().trim().into(),
                            value,
                            choices: says.options(),
                            ..Part::default()
                        });
                    }
                    continue;
                }
                let v = r.value.get().trim().to_string();
                if let Some(kind) = r.what.part() {
                    let sent = r.sent.get();
                    if !v.is_empty() && sent.id.is_some() {
                        let label = r.label.get().trim().into();
                        let size = sent.id.is_some().then_some(sent.size);
                        e.parts.push(Part {
                            kind,
                            label,
                            value: v,
                            file: sent.id,
                            size,
                            ..Part::default()
                        });
                    }
                    continue;
                }
                let v = Some(v).filter(|v| !v.is_empty());
                match r.what {
                    What::Organisation => e.organisation_name = v,
                    What::Role => e.role = v,
                    What::Phone => e.phone = v,
                    What::Email => e.email = v,
                    What::Met => e.met = v,
                    What::Speciality => e.speciality = v,
                    What::Interests => e.interests = v,
                    What::About => e.about = v,
                    What::How => e.how = v,
                    What::Years => e.years.extend(self.years.get().iter().filter_map(|y| {
                        Some(Year {
                            year: year_of(&y.year.get())?,
                            what: y.what.get().trim().into(),
                            ticket: None,
                        })
                    })),
                    What::File | What::Own(_) => {}
                }
            }
            let mut notes: Vec<_> = self
                .my_notes
                .get()
                .into_iter()
                .map(|n| (Some(n.id), n.body.get()))
                .collect();
            notes.push((None, self.note.get()));
            notes.retain(|(_, body)| !body.trim().is_empty());
            (e, notes)
        })
    }
}

/// Starts a group's name among the ids of groups: it has none yet.
const NEW: &str = "+";

/// Whether these name the same group, as the database compares them.
fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// The name typed for a group, when it can be one and none of these has it.
fn new_group(typed: &str, there: &[SelectOption]) -> Option<String> {
    let name = typed.trim();
    let fits = (1..=80).contains(&name.chars().count());
    (fits && !there.iter().any(|o| same_name(&o.label, name))).then(|| name.to_string())
}

/// A field with ✕ beside it.
#[component]
fn Removable(name: Signal<String>, on_remove: Callback<()>, children: Children) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", name.get());
        t(ui.lang.get(), "ct-remove", Some(&a))
    });
    view! {
        <div class="ct-removable">
            {children()}
            <IconButton icon=Icon::Close label=label on_click=on_remove />
        </div>
    }
}

#[component]
pub fn ContactForm(
    form: Form,
    #[prop(into)] book: Signal<Option<Book>>,
    picker: Picker,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    /// Sends a part's file.
    on_file: Callback<Sending>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if form.id.with(String::is_empty) {
            return t(lang, "ct-add-entry", None);
        }
        let mut a = FluentArgs::new();
        a.set("name", form.called.get());
        t(lang, "ct-edit-entry", Some(&a))
    });
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all = book.with(|b| {
            b.iter()
                .flat_map(|b| &b.groups)
                .filter(|g| g.write)
                .map(|g| SelectOption {
                    value: g.id.clone(),
                    label: group_name(lang, g.builtin.as_deref(), &g.name),
                })
                .collect::<Vec<_>>()
        });
        all.extend(form.made.get().into_iter().map(|name| SelectOption {
            value: format!("{NEW}{name}"),
            label: name,
        }));
        all
    });
    let writes = Memo::new(move |_| !options.with(Vec::is_empty));
    // A group says who reads and writes, so only the app admin writes a new one here.
    let admin = Memo::new(move |_| book.with(|b| b.as_ref().is_some_and(|b| b.manage.is_some())));
    let own_group = OwnChoice {
        offer: Callback::new(move |typed: String| {
            let lang = ui.lang.get();
            if !admin.get() {
                return None;
            }
            let mut a = FluentArgs::new();
            a.set("name", options.with(|o| new_group(&typed, o))?);
            let who = t(lang, "ct-new-group-who", None);
            Some(format!("{}\n{who}", t(lang, "ct-new-group", Some(&a))))
        }),
        add: Callback::new(move |typed: String| {
            let name = typed.trim().to_string();
            // Its own name, where the list shows it in another language.
            let there = book.with_untracked(|b| {
                let mut all = b.iter().flat_map(|b| &b.groups);
                all.find(|g| g.write && same_name(&g.name, &name))
                    .map(|g| g.id.clone())
            });
            let id = there.unwrap_or_else(|| {
                form.made.update(|m| m.push(name.clone()));
                format!("{NEW}{name}")
            });
            form.groups.update(|all| {
                let mut picked = split_many(all);
                if !picked.contains(&id) {
                    picked.push(id);
                }
                *all = picked.join(MANY_SEP);
            });
        }),
    };
    let find_group = Signal::derive(move || {
        let key = if admin.get() {
            "ct-find-group"
        } else {
            "ct-search"
        };
        t(ui.lang.get(), key, None)
    });
    let gives = Memo::new(move |_| {
        let mut ids = form.groups.with(|g| split_many(g));
        ids.extend(form.kept.get());
        book.with(|b| b.as_ref().is_some_and(|b| is_sponsoring(b, &ids)))
    });
    // What is wrong shows once Save was pressed.
    let wrong = move |f: Box<dyn Fn() -> Option<&'static str> + Send + Sync>| {
        Signal::derive(move || {
            form.tried
                .get()
                .then(&f)
                .flatten()
                .map(|k| t(ui.lang.get(), k, None))
        })
    };
    let no_name = wrong(Box::new(move || {
        form.name
            .with(|n| n.trim().is_empty())
            .then_some("ct-group-no-name")
    }));
    let no_group = wrong(Box::new(move || {
        form.no_group(writes.get()).then_some("ct-no-group")
    }));
    let root = NodeRef::<leptos::html::Div>::new();
    // To the first field that is wrong, or to one just added.
    let focus = move |at: String, wait: u64| {
        set_timeout(
            move || {
                use wasm_bindgen::JsCast;
                if let Some(el) = root
                    .get_untracked()
                    .and_then(|r| r.query_selector(&at).ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            },
            std::time::Duration::from_millis(wait),
        );
    };
    let save = Callback::new(move |_| {
        form.tried.set(true);
        if untrack(|| form.right(writes.get())) {
            on_save.run(());
        } else {
            focus("[aria-invalid=\"true\"], .ct-file-wrong".into(), 30);
        }
    });

    let kinds = move || {
        let one = move |k: Kind, label: &'static str| {
            let on = move || form.kind.get() == k;
            view! {
                <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=on
                    aria-checked=move || on().to_string() on:click=move |_| form.kind.set(k)>{tr(label)}</button>
            }
        };
        form.id.with(String::is_empty).then(|| {
            view! {
                <div class="choice ct-kinds" role="radiogroup" aria-label=title>
                    {one(Kind::Person, "ct-a-person")}
                    {one(Kind::Organisation, "ct-an-organisation")}
                </div>
            }
        })
    };

    let years = move || {
        form.years
            .get()
            .into_iter()
            .map(|y| {
                let year = wrong(Box::new(move || Form::year_wrong(&y).0));
                let what = wrong(Box::new(move || Form::year_wrong(&y).1));
                view! {
                    <TextField label=tr("ct-year") value=y.year error=year inputmode="numeric" autocomplete="off" />
                    <TextField label=tr("ct-what") value=y.what error=what autocomplete="off" />
                }
            })
            .collect_view()
    };
    let one = move |r: Row| {
        let name = Signal::derive(move || t(ui.lang.get(), r.what.key(gives.get()), None));
        let remove = Callback::new(move |_| {
            if let Some(id) = r.sent.with_untracked(|s| s.id.clone()) {
                form.loose.update(|l| {
                    if !l.contains(&id) {
                        l.push(id);
                    }
                });
            }
            form.rows.update(|all| all.retain(|x| x.key != r.key));
            if r.what == What::Years {
                form.years.set(Vec::new());
            }
        });
        // A part with fields of its own: its name, Remove, and the fields under them.
        let part = move |fields: AnyView| {
            view! {
                <div class="ct-part">
                    <div class="ct-part-head">
                        {match r.says {
                            Some(says) => view! { <OwnKind of=says /> }.into_any(),
                            None => view! { <h3 class="t-label">{name}</h3> }.into_any(),
                        }}
                        <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=remove />
                    </div>
                    {fields}
                </div>
            }
            .into_any()
        };
        let what_it_is = move || {
            view! { <TextField label=tr("ct-what-it-is") value=r.label autocomplete="off" /> }
        };
        let field = match r.what {
            What::Years => part(
                view! {
                    {years}
                    <Button label=tr("ct-add-year") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        form.year("", "");
                        focus(".ct-part-years .field:nth-last-of-type(2) input".into(), 30);
                    }) />
                }
                .into_any(),
            ),
            What::File => part(
                view! {
                    {what_it_is()}
                    <FilePart row=r tried=form.tried on_file=on_file />
                }
                .into_any(),
            ),
            What::Own(_) => r
                .says
                .map(|says| part(view! { {what_it_is()}<OwnAnswer of=says /> }.into_any()))
                .into_any(),
            What::About | What::How => view! {
                <Removable name=name on_remove=remove>
                    <TextArea label=name value=r.value />
                </Removable>
            }
            .into_any(),
            What::Phone => view! {
                <Removable name=name on_remove=remove>
                    <TextField label=name value=r.value kind="tel" inputmode="tel" autocomplete="off" />
                </Removable>
            }
            .into_any(),
            What::Email => {
                let error = wrong(Box::new(move || r.value.with(|v| email_wrong(v))));
                view! {
                    <Removable name=name on_remove=remove>
                        <TextField label=name value=r.value error=error kind="email" inputmode="email" autocomplete="off" />
                    </Removable>
                }
                .into_any()
            }
            _ => view! {
                <Removable name=name on_remove=remove>
                    <TextField label=name value=r.value autocomplete="off" />
                </Removable>
            }
            .into_any(),
        };
        view! { <div class="ct-one" class:ct-part-years=r.what == What::Years data-row=r.key>{field}</div> }
    };

    let this_year = js_sys::Date::new_0().get_full_year() as i32;
    let my_notes = move || {
        let lang = ui.lang.get();
        form.my_notes
            .get()
            .into_iter()
            .map(|n| {
                let mut a = FluentArgs::new();
                a.set("day", day(lang, &n.on, this_year));
                let name = Signal::stored(t(lang, "ct-your-note", Some(&a)));
                let id = n.id.clone();
                let remove = Callback::new(move |_| {
                    form.my_notes.update(|all| all.retain(|x| x.id != id));
                });
                view! {
                    <Removable name=name on_remove=remove><TextArea label=name value=n.body /></Removable>
                }
            })
            .collect_view()
    };
    let shared = Signal::derive(move || {
        let lang = ui.lang.get();
        let names: Vec<_> = form
            .shared
            .with(|s| s.iter().map(|r| reader_name(lang, r)).collect());
        match names.is_empty() {
            true => t(lang, "ct-nobody", None),
            false => names.join(comma(lang)),
        }
    });
    let message = move || {
        let lang = ui.lang.get();
        if offline.get() {
            return Some(
                view! {
                    <p class="offline-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{t(lang, "ct-form-offline", None)}</span>
                    </p>
                }
                .into_any(),
            );
        }
        let mut a = FluentArgs::new();
        a.set("code", whole(&form.failed.get()?));
        Some(
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(lang, "ct-not-saved", Some(&a))}</span>
                </p>
            }
            .into_any(),
        )
    };
    let there = move || {
        let mut rows = form.rows.get();
        rows.retain(|r| form.fits(r.what));
        rows
    };
    let fields = view! {
        <h2 class=if phone { "t-title" } else { "t-title ct-form-title" }>{title}</h2>
        {message}
        {kinds}
        <TextField label=tr("ct-name-must") value=form.name error=no_name autocomplete="off" />
        <Show when=move || writes.get() || admin.get()>
            <Select label=tr("ct-groups") options=options value=form.groups error=no_group many=true
                search=find_group own=own_group />
        </Show>
        <For each=there key=|r| r.key let:r>{one(r)}</For>
        <Button label=tr("ct-add-part") kind=ButtonKind::Secondary
            on_click=Callback::new(move |_| form.parts_open.set(true)) />
        {my_notes}
        <TextArea label=tr("ct-a-note") value=form.note />
        <ListCard>
            <ListRow title=tr("ct-shared") caption=shared end=RowEnd::Chevron
                on_click=Callback::new(move |_| picker.start(form.shared.get_untracked())) />
        </ListCard>
    };
    let save_button = move || {
        view! { <Button label=tr("profile-save") busy=form.saving disabled=offline on_click=save /> }
    };
    let added = Callback::new(move |what: What| {
        form.parts_open.set(false);
        match what {
            What::Own(kind) => form.own(kind, "", "", &[]),
            _ => form.row(what, "", ""),
        }
        if what == What::Years {
            form.year("", "");
        }
        // Once the sheet is gone.
        let key = form.next.get_value();
        let row = form
            .rows
            .with_untracked(|r| r.last().map(|r| r.key))
            .unwrap_or(key);
        focus(
            format!("[data-row=\"{row}\"] :is(input, textarea, .field-select)"),
            200,
        );
    });
    view! {
        <div class="ct-form" class:ct-form-phone=phone node_ref=root>
            {fields}
            {if phone {
                view! { <div class="ct-form-bar">{save_button()}</div> }.into_any()
            } else {
                view! {
                    <div class="ct-form-end">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=form.saving
                            on_click=Callback::new(move |_| form.end()) />
                        {save_button()}
                    </div>
                }
                .into_any()
            }}
            <PartsSheet form=form gives=gives on_pick=added />
        </div>
    }
}

/// The file of a part, as every uploader shows it (P1.24): chosen, on its way, there, or
/// why it isn't.
#[component]
fn FilePart(
    row: Row,
    #[prop(into)] tried: Signal<bool>,
    on_file: Callback<Sending>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let sent = row.sent;
    let input = NodeRef::<leptos::html::Input>::new();
    // Kept to send it again.
    let kept = StoredValue::new_local(None::<web_sys::File>);
    let choose = Callback::new(move |_: ()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let send = move |f: web_sys::File| {
        sent.update(|s| {
            s.failed = None;
            s.going = Some(0);
        });
        on_file.run((sent, f));
    };
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let Some(f) = i.files().and_then(|f| f.get(0)) else {
            return;
        };
        // Picking the same file again must count as a change.
        i.set_value("");
        row.value.set(f.name());
        let size = f.size();
        sent.set(Sent {
            size: size as u64,
            ..Sent::default()
        });
        if size > f64::from(FILE_MB) * 1_000_000.0 {
            sent.update(|s| s.failed = Some("F-413".into()));
            return;
        }
        kept.set_value(Some(f.clone()));
        send(f);
    };
    let again = Callback::new(move |_: ()| match kept.get_value() {
        Some(f) => send(f),
        None => choose.run(()),
    });
    let state = Signal::derive(move || {
        let lang = ui.lang.get();
        let s = sent.get();
        if let Some(p) = s.going {
            return UploadState::Uploading(p);
        }
        match s.failed.as_deref() {
            None => UploadState::Saved,
            Some("F-413") => UploadState::Failed {
                caption: too_large(lang, FILE_MB, None),
                retry: false,
            },
            Some("F-500") => UploadState::Failed {
                caption: stopped(lang),
                retry: true,
            },
            Some(code) => {
                let mut a = FluentArgs::new();
                a.set("code", whole(code));
                UploadState::Failed {
                    caption: t(lang, "ap-file-failed", Some(&a)),
                    retry: false,
                }
            }
        }
    });
    let name = Signal::derive(move || {
        let mb = sent.with(|s| s.size) as f64 / 1_000_000.0;
        format!("{}, {:.1} MB", row.value.get(), mb.max(0.1))
    });
    let there = Memo::new(move |_| sent.with(|s| *s != Sent::default()));
    // Nothing chosen yet, or one refused for good.
    let picks = Memo::new(move |_| {
        !there.get() || matches!(state.get(), UploadState::Failed { retry: false, .. })
    });
    let limit = move || {
        let mut a = FluentArgs::new();
        a.set("n", FILE_MB);
        t(ui.lang.get(), "ct-file-limit", Some(&a))
    };
    let waits = move || tried.get() && sent.with(|s| s.going.is_some());
    let wrong = move || tried.get() && sent.with(|s| s.going.is_some() || s.failed.is_some());
    view! {
        <div class="ct-file" class:ct-file-wrong=wrong tabindex="-1">
            <input type="file" hidden node_ref=input on:change=on_pick />
            <Show when=move || there.get()>
                <UploadRow name=name state=state on_retry=again />
            </Show>
            <Show when=waits>
                <p class="field-note t-caption field-note-error" role="alert">{move || t(ui.lang.get(), "ct-file-wait", None)}</p>
            </Show>
            <Show when=move || picks.get()>
                <div class="af-file-pick">
                    <Button label=Signal::derive(move || t(ui.lang.get(), "af-choose", None))
                        kind=ButtonKind::Secondary on_click=choose />
                    <span class="t-caption af-help">{limit}</span>
                </div>
            </Show>
        </div>
    }
}

/// Add a part (291:41634): what isn't there yet, and the writer's own as often as needed.
#[component]
fn PartsSheet(
    form: Form,
    #[prop(into)] gives: Signal<bool>,
    on_pick: Callback<What>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let rows = move || {
        let there: Vec<What> = form.rows.with(|r| r.iter().map(|r| r.what).collect());
        let rows = What::of(form.kind.get())
            .iter()
            .copied()
            .chain(OWN)
            .filter(|w| w.part().is_some() || !there.contains(w))
            .map(|w| {
                view! {
                    <ListRow title=tr(w.key(gives.get())) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| on_pick.run(w)) />
                }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard> }
    };
    view! {
        <Sheet open=form.parts_open title=tr("ct-add-part") form=true wide=true>
            <div class="ct-sheet">{rows}</div>
        </Sheet>
    }
}

/// Who a contact is shared with, being chosen.
#[derive(Clone, Copy)]
pub struct Picker {
    pub open: RwSignal<bool>,
    pub finder: Finder,
    /// Those it was shared with when this opened: listed until something is typed.
    before: RwSignal<Vec<Reader>>,
    pub ticked: RwSignal<Vec<Reader>>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl Picker {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            finder: Finder::new(),
            before: RwSignal::new(Vec::new()),
            ticked: RwSignal::new(Vec::new()),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }
    pub fn start(&self, with: Vec<Reader>) {
        self.finder.words.set(String::new());
        self.before.set(with.clone());
        self.ticked.set(with);
        self.failed.set(None);
        self.open.set(true);
    }
}

/// What someone it is shared with is called; a title in the person's language.
pub fn reader_name(lang: Lang, r: &Reader) -> String {
    match r.everyone {
        true => title_name(lang, r.builtin.as_deref(), &r.name),
        false => r.name.clone(),
    }
}

/// What tells who that is: a person's title, or that it is everyone who holds this one.
pub fn reader_line(lang: Lang, r: &Reader) -> Option<String> {
    if r.everyone {
        return Some(t(lang, "ct-everyone", None));
    }
    let title = r.title.as_ref()?;
    Some(title_name(lang, r.builtin.as_deref(), title))
}

/// The titles whose words hold every word typed, in this language or as they were written.
fn titles_found(lang: Lang, titles: &[GroupTitle], typed: &str) -> Vec<Reader> {
    let typed = plain(typed);
    let words: Vec<_> = typed.split_whitespace().collect();
    let all = titles.iter().cloned().map(Reader::from);
    all.filter(|r| {
        let said = [plain(&reader_name(lang, r)), plain(&r.name)];
        !words.is_empty() && words.iter().all(|w| said.iter().any(|s| s.contains(w)))
    })
    .collect()
}

/// Shared with (291:41997, 994:87125): people are found by name, username or student ID,
/// titles by their name, and ticked.
#[component]
pub fn ShareSheet(
    picker: Picker,
    #[prop(into)] titles: Signal<Vec<GroupTitle>>,
    on_done: Callback<Vec<Reader>>,
    /// What they are picked for, when it isn't sharing (P7.11).
    #[prop(default = "ct-shared")]
    heading: &'static str,
    /// Under the heading: what it is for, and who has it another way (P7.09).
    #[prop(optional, into)]
    note: Signal<Option<String>>,
    /// That it wasn't saved, with `$code`.
    #[prop(default = "ct-not-shared")]
    not_done: &'static str,
    /// The ticked are added to who is there: "Add 2", and on PC a way out (286:34106).
    #[prop(optional)]
    adds: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let rows = move || {
        let lang = ui.lang.get();
        let all: Vec<(Reader, Option<String>)> =
            if picker.finder.words.with(|w| w.trim().is_empty()) {
                let mut all = picker.before.get();
                let new = picker.ticked.get();
                all.extend(
                    new.into_iter()
                        .filter(|r| !all.iter().any(|b| b.id == r.id))
                        .collect::<Vec<_>>(),
                );
                all.into_iter()
                    .map(|r| {
                        let line = reader_line(lang, &r);
                        (r, line)
                    })
                    .collect()
            } else {
                // Titles first: they are here at once, people come a moment later under them.
                let typed = picker.finder.words.get();
                let found = titles.with(|all| titles_found(lang, all, &typed));
                let everyone = found.into_iter().map(|r| {
                    let line = reader_line(lang, &r);
                    (r, line)
                });
                let found = picker.finder.found.get();
                everyone
                    .chain(found.into_iter().map(|p| {
                        let user = crate::screens::ticket_words::found_under(lang, &p);
                        let reader = Reader {
                            id: p.id,
                            name: p.name,
                            ..Reader::default()
                        };
                        (reader, user)
                    }))
                    .collect()
            };
        if all.is_empty() {
            return picker.finder.none.get().then(|| {
                view! { <p class="t-body ct-nobody" role="status">{t(lang, "tg-none", None)}</p> }
                    .into_any()
            });
        }
        let rows = all
            .into_iter()
            .map(|(r, under)| {
                let id = r.id.clone();
                let on = move || picker.ticked.with(|t| t.iter().any(|x| x.id == id));
                let on2 = on.clone();
                let on3 = on.clone();
                let who = r.clone();
                let name = reader_name(lang, &r);
                let avatar = match r.everyone {
                    true => view! {
                        <span class="past-avatar ct-avatar ct-avatar-tick" aria-hidden="true">
                            <IconView icon=Icon::People size=18 />
                        </span>
                    }.into_any(),
                    false => view! { <Avatar name=name.clone() class="ct-avatar-tick" /> }.into_any(),
                };
                view! {
                    <button type="button" role="checkbox" class="ct-tick" aria-checked=move || on().to_string()
                        on:click=move |_| picker.ticked.update(|t| {
                            match t.iter().position(|x| x.id == who.id) {
                                Some(i) => { t.remove(i); }
                                None => t.push(who.clone()),
                            }
                        })>
                        {avatar}
                        <span class="row-text">
                            <span class="t-body">{name}</span>
                            {under.map(|u| view! { <span class="t-caption ct-tick-under">{u}</span> })}
                        </span>
                        <span class="check-box ct-box" class:ct-box-on=on2 aria-hidden="true">
                            {move || on3().then(|| view! { <IconView icon=Icon::Check size=18 /> })}
                        </span>
                    </button>
                }
            })
            .collect_view();
        Some(view! { <div class="ct-ticks">{rows}</div> }.into_any())
    };
    let failed = move || {
        let mut a = FluentArgs::new();
        a.set("code", whole(&picker.failed.get()?));
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), not_done, Some(&a))}</span>
            </p>
        })
    };
    let none = Signal::derive(move || adds && picker.ticked.with(Vec::is_empty));
    let done = Signal::derive(move || {
        let lang = ui.lang.get();
        if !adds {
            return t(lang, "mu-done", None);
        }
        if none.get() {
            return t(lang, "ct-add", None);
        }
        let mut a = FluentArgs::new();
        a.set("n", picker.ticked.with(Vec::len));
        t(lang, "it-add-n", Some(&a))
    });
    view! {
        <Sheet open=picker.open title=tr(heading) form=true wide=true
            actions=Box::new(move || view! {
                {adds.then(|| view! {
                    <span class="ct-add-cancel">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=picker.saving
                            on_click=Callback::new(move |_| picker.open.set(false)) />
                    </span>
                })}
                <span class="ct-wide-action" class:ct-add-go=adds>
                    <Button label=done busy=picker.saving disabled=none
                        on_click=Callback::new(move |_| on_done.run(picker.ticked.get_untracked())) />
                </span>
            }.into_any())>
            <div class="ct-sheet">
                {failed}
                {move || note.get().map(|n| view! { <p class="tt-says t-body">{n}</p> })}
                <TextField label=Signal::derive(move || t(ui.lang.get(), if titles.with(Vec::is_empty) { "ct-find-person" } else { "ct-find-reader" }, None)) value=picker.finder.words autocomplete="off" />
                {rows}
            </div>
        </Sheet>
    }
}

/// Debug addresses: everyone in the media team.
pub fn media_team() -> Reader {
    Reader {
        id: "media".into(),
        name: "Media team".into(),
        everyone: true,
        title: None,
        builtin: Some("media_team".into()),
    }
}

impl Picker {
    /// Debug addresses: a title and a person found, the title ticked (994:87125).
    pub fn show_title(&self, lang: Lang) {
        let (typed, name, user) = match lang {
            Lang::Ar => ("فري", "فريد العربي", "farid.larbi"),
            Lang::Fr => ("Méd", "Mohamed Larbi", "mohamed.larbi"),
            Lang::En => ("Med", "Mohamed Larbi", "mohamed.larbi"),
        };
        self.finder.words.set(typed.into());
        self.finder
            .found
            .set(vec![wameedh_supa::people::FoundPerson {
                id: "larbi".into(),
                name: name.into(),
                username: Some(user.into()),
                ..Default::default()
            }]);
        self.ticked.update(|t| t.push(media_team()));
    }

    /// Debug addresses: two people found.
    pub fn show_found(&self, lang: Lang) {
        let ar = lang == Lang::Ar;
        let one =
            |id: &str, en: &str, arabic: &str, user: &str| wameedh_supa::people::FoundPerson {
                id: id.into(),
                name: if ar { arabic } else { en }.into(),
                username: Some(user.into()),
                ..Default::default()
            };
        let found = vec![
            one("rami", "Rami Ziani", "رامي زياني", "rami.ziani"),
            one("ramzi", "Ramzi Belaid", "رمزي بلعيد", "ramzi.belaid"),
        ];
        self.finder.words.set(if ar { "رام" } else { "Ram" }.into());
        self.finder.found.set(found);
        self.ticked.update(|t| {
            if !t.iter().any(|r| r.id == "rami") {
                t.push(Reader {
                    id: "rami".into(),
                    name: if ar {
                        "رامي زياني"
                    } else {
                        "Rami Ziani"
                    }
                    .into(),
                    ..Reader::default()
                });
            }
        });
    }
}

impl Form {
    /// Debug addresses: opens it filled, `#contact-<state>`.
    pub fn show_state(&self, lang: Lang, book: &Book, state: &str) {
        let find = |id: &str| book.entries.iter().find(|e| e.id == id).cloned();
        let ar = lang == Lang::Ar;
        let say = |en: &str, arabic: &str| if ar { arabic } else { en }.to_string();
        let abdallah = Reader {
            id: "abdallah".into(),
            name: say("Abdallah Attia", "عبد الله عطية"),
            title: Some("President".into()),
            builtin: Some("president".into()),
            ..Reader::default()
        };
        let note = say(
            "Gives components rather than money. Wants a visit to the club room before saying yes.",
            "يقدّم مكونات بدل المال. يريد زيارة قاعة النادي قبل أن يوافق.",
        );
        let both = ["sponsoring", "relations"].join(MANY_SEP);
        if state == "edit" {
            if let Some(e) = find("samir") {
                self.edit(book, &e);
            }
            return;
        }
        self.add(Some(book), Kind::Person, "sponsoring");
        self.groups.set(both);
        if state == "new" {
            return;
        }
        self.shared.set(vec![abdallah]);
        match state {
            "file" | "filerefused" => {
                self.kind.set(Kind::Organisation);
                self.name.set("Brandt Algérie".into());
                self.groups.set("sponsoring".into());
                let sent = |size: u64| Sent {
                    size,
                    ..Sent::default()
                };
                let agreement = say("The agreement", "الاتفاقية");
                let catalogue = say("Their catalogue", "دليل منتجاتهم");
                if state == "file" {
                    let there = Sent {
                        id: Some("agreement".into()),
                        ..sent(2_400_000)
                    };
                    self.file(What::File, &agreement, "agreement-2026.pdf", there);
                    let going = Sent {
                        going: Some(62),
                        ..sent(8_100_000)
                    };
                    self.file(What::File, &catalogue, "catalogue.pdf", going);
                    self.row(What::File, "", "");
                    return;
                }
                let refused = |size: u64, code: &str| Sent {
                    failed: Some(code.into()),
                    ..sent(size)
                };
                let video = say("Visit of their factory", "زيارة مصنعهم");
                self.file(
                    What::File,
                    &video,
                    "visit.mp4",
                    refused(84_000_000, "F-413"),
                );
                self.file(
                    What::File,
                    &agreement,
                    "agreement-2026.pdf",
                    refused(2_400_000, "F-500"),
                );
                let going = Sent {
                    going: Some(62),
                    ..sent(8_100_000)
                };
                self.file(What::File, &catalogue, "catalogue.pdf", going);
                self.tried.set(true);
                return;
            }
            "company2" | "parts" | "incomplete" => {
                self.kind.set(Kind::Organisation);
                self.name.set("Brandt Algérie".into());
                self.groups.set("sponsoring".into());
                if state != "company2" {
                    if state == "incomplete" {
                        self.groups.set(String::new());
                    }
                    self.row(What::Years, "", "");
                    self.year("", &say("Sensors and small motors", "حسّاسات ومحركات صغيرة"));
                    if state == "parts" {
                        self.rows.set(Vec::new());
                        self.own(
                            PartKind::Link,
                            &say("Their catalogue", "دليل منتجاتهم"),
                            "brandt.dz/catalogue",
                            &[],
                        );
                        self.own(
                            PartKind::Date,
                            &say("Next visit", "الزيارة القادمة"),
                            "2027-01-12",
                            &[],
                        );
                        self.own(
                            PartKind::Text,
                            &say("Best time to call", "أفضل وقت للاتصال"),
                            &say("Mornings, before 11:00", "صباحًا، قبل 11:00"),
                            &[],
                        );
                    }
                    self.tried.set(state == "incomplete");
                    return;
                }
                self.row(
                    What::About,
                    "",
                    &say(
                        "Home appliances and electronics, Sétif",
                        "أجهزة منزلية وإلكترونيك، سطيف",
                    ),
                );
                self.row(What::Years, "", "");
                self.year(
                    "2026",
                    &say("Sensors and small motors", "حسّاسات ومحركات صغيرة"),
                );
                return;
            }
            _ => {}
        }
        self.note.set(note);
        if state == "noname" {
            self.tried.set(true);
            return;
        }
        if let Some(e) = find("samir") {
            self.name.set(e.name);
            let email = if state == "wrongemail" {
                Some("s.haddad@brandt".to_string())
            } else {
                e.email
            };
            for (what, v) in [
                (What::Organisation, e.organisation_name),
                (What::Role, Some(say("Partnerships", "الشراكات"))),
                (What::Phone, Some("0661 23 45 67".into())),
                (What::Email, email),
                (What::Met, e.met),
            ] {
                self.row(what, "", &v.unwrap_or_default());
            }
        }
        match state {
            "wrongemail" => self.tried.set(true),
            "addpart" => self.parts_open.set(true),
            "groupwritten" | "groupadded" => self.groups.set("sponsoring".into()),
            "saving" => self.saving.set(true),
            "notsaved" => self.failed.set(Some("D-500".into())),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_email_says_what_is_missing() {
        assert_eq!(email_wrong(""), None);
        assert_eq!(email_wrong(" s.haddad@brandt.dz "), None);
        assert_eq!(email_wrong("s.haddad@brandt"), Some("ct-email-ending"));
        assert_eq!(email_wrong("s.haddad@brandt."), Some("ct-email-ending"));
        assert_eq!(email_wrong("s.haddad"), Some("ct-email-whole"));
        assert_eq!(email_wrong("s haddad@brandt.dz"), Some("ct-email-whole"));
        assert_eq!(email_wrong("@brandt.dz"), Some("ct-email-whole"));
    }

    #[test]
    fn a_year_is_a_year() {
        assert_eq!(year_of(" 2026 "), Some(2026));
        assert_eq!(year_of("26"), None);
        assert_eq!(year_of("soon"), None);
    }

    #[test]
    fn a_contact_opened_and_saved_is_the_same() {
        let owner = Owner::new();
        owner.with(|| {
            let e = Entry {
                id: "a".into(),
                name: "Samir Haddad".into(),
                role: Some("Partnerships".into()),
                email: Some("s@brandt.dz".into()),
                groups: vec!["g".into(), "other".into()],
                parts: vec![Part {
                    kind: PartKind::Date,
                    label: "Birthday".into(),
                    value: "1990-03-14".into(),
                    ..Part::default()
                }],
                ..Entry::default()
            };
            let book = Book {
                groups: vec![wameedh_supa::contacts::Group {
                    id: "g".into(),
                    write: true,
                    ..Default::default()
                }],
                ..Book::default()
            };
            let form = Form::new();
            form.edit(&book, &e);
            // The group they don't write in is kept.
            assert_eq!(form.kept.get_untracked(), ["other"]);
            assert!(untrack(|| form.right(true)));
            assert_eq!(form.written(), (e.clone(), vec![]));
            // Left and opened again, what was typed is still there; cancelled, it isn't.
            form.name.set("Samir H".into());
            form.open.set(false);
            form.edit(&book, &e);
            assert_eq!(form.written().0.name, "Samir H");
            form.end();
            form.edit(&book, &e);
            assert_eq!(form.written().0.name, "Samir Haddad");
        });
    }

    #[test]
    fn a_file_is_waited_for_and_left_out_until_it_is_there() {
        Owner::new().with(|| {
            let form = Form::new();
            form.add(None, Kind::Organisation, "");
            form.name.set("Brandt".into());
            // Added, and nothing chosen.
            form.row(What::File, "Agreement", "");
            assert!(untrack(|| form.right(false)));
            assert!(form.written().0.parts.is_empty());
            let sent = form.rows.get_untracked()[0].sent;
            form.rows.get_untracked()[0].value.set("a.pdf".into());
            sent.set(Sent {
                size: 5,
                going: Some(10),
                ..Sent::default()
            });
            assert!(!untrack(|| form.right(false)) && form.has(sent));
            assert!(form.keeps(""));
            sent.set(Sent {
                id: Some("f".into()),
                size: 5,
                ..Sent::default()
            });
            assert!(untrack(|| form.right(false)));
            let part = form.written().0.parts[0].clone();
            assert_eq!((part.file.as_deref(), part.size), (Some("f"), Some(5)));
            // Cancelled: the file belongs to nothing.
            form.loose.set(vec!["f".into()]);
            assert_eq!(untrack(|| form.left_over()), None);
            form.end();
            assert!(!form.has(sent));
            assert_eq!(untrack(|| form.left_over()), Some(vec!["f".into()]));
        });
    }

    #[test]
    fn an_empty_part_is_left_out() {
        Owner::new().with(|| {
            let form = Form::new();
            form.add(None, Kind::Organisation, "");
            form.name.set("Brandt".into());
            form.row(What::Phone, "", "  ");
            form.own(PartKind::Text, "Speaks", "", &[]);
            // A person's part, hidden for an organisation.
            form.row(What::Role, "", "HR");
            form.row(What::Years, "", "");
            form.year("", "");
            assert!(untrack(|| form.right(false)));
            let (e, notes) = form.written();
            assert_eq!(
                (e.phone, e.role, e.parts.len(), notes.len()),
                (None, None, 0, 0)
            );
            assert!(e.years.is_empty());
            form.year("26", "Sensors");
            assert!(!untrack(|| form.right(false)));
        });
    }

    #[test]
    fn a_group_is_offered_when_none_has_that_name() {
        let there = ["Sponsoring", "Élèves"].map(|l| SelectOption {
            value: l.into(),
            label: l.into(),
        });
        assert_eq!(new_group(" Alumni ", &there), Some("Alumni".into()));
        assert_eq!(new_group("Sponsor", &there), Some("Sponsor".into()));
        // As the database compares: capitals aside, accents not.
        assert_eq!(new_group("sponsoring ", &there), None);
        assert_eq!(new_group("élèves", &there), None);
        assert_eq!(new_group("Eleves", &there), Some("Eleves".into()));
        assert_eq!(new_group("  ", &there), None);
        assert_eq!(new_group(&"a".repeat(81), &there), None);
    }

    #[test]
    fn a_new_group_goes_with_the_contact() {
        Owner::new().with(|| {
            let form = Form::new();
            form.add(None, Kind::Person, "");
            form.made.set(vec!["Alumni".into(), "Unticked".into()]);
            form.groups
                .set(["g1".to_string(), format!("{NEW}Alumni")].join(MANY_SEP));
            let e = form.written().0;
            assert_eq!(
                (e.groups, e.new_groups),
                (vec!["g1".to_string()], vec!["Alumni".to_string()])
            );
            // Left without saving: the next one starts without it.
            form.end();
            form.add(None, Kind::Person, "");
            assert!(untrack(|| form.made.get()).is_empty());
        });
    }

    #[test]
    fn titles_are_found_by_their_words() {
        let titles = [
            ("m", "Media team", Some("media_team")),
            ("d", "Drivers", None),
        ]
        .map(|(id, name, builtin)| GroupTitle {
            id: id.into(),
            name: name.into(),
            builtin: builtin.map(Into::into),
        });
        let found = |lang, typed: &str| -> Vec<String> {
            let all = titles_found(lang, &titles, typed);
            all.iter().map(|r| reader_name(lang, r)).collect()
        };
        assert_eq!(found(Lang::En, "tea med"), ["Media team"]);
        assert_eq!(found(Lang::Fr, "equipe"), ["Équipe médias"]);
        assert_eq!(found(Lang::Fr, "media team"), ["Équipe médias"]);
        assert_eq!(found(Lang::Ar, "الإعلام"), ["فريق الإعلام"]);
        assert_eq!(found(Lang::En, "e"), ["Media team", "Drivers"]);
        assert!(found(Lang::En, " ").is_empty());
        let line = reader_line(Lang::En, &media_team());
        assert_eq!(line.as_deref(), Some("Everyone with this title"));
    }
}
