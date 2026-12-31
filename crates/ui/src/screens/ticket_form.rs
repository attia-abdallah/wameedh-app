//! New task or ticket (P7.02: phone 288:33978, PC 288:35068), and changing one: who it is
//! for and a title are asked for, the rest is optional. Half written, it stays when it is
//! left, until it is sent or cancelled.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::tasks::{About, Draft, Item, Page, Part, TargetTitle, Targets, To};
use wameedh_supa::text::{Block, from_plain, plain, ready};

use crate::app::Ui;
use crate::controls::menu::{ChoiceMenu, lift};
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichText, RowEnd, Select, SelectOption,
    Sheet, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::Sent;
use crate::screens::contacts::comma;
use crate::screens::no_posts::Finder;
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::ticket::failure;
use crate::screens::ticket_files::{FileNote, FileRows, Files, SendFile};
use crate::screens::ticket_words::{args, day_said, found_under, target_name};

/// The kinds a part can be, in the menu's order.
pub const KINDS: [&str; 8] = [
    "text",
    "checklist",
    "choices",
    "date",
    "file",
    "link",
    "person",
    "pictures",
];

fn kind_key(kind: &str) -> String {
    format!("tkt-part-{kind}")
}

/// Over the part itself: "File", where the list to add from says "A file" (288:34334).
fn head_key(kind: &str) -> String {
    match kind {
        "date" | "file" | "link" | "person" => format!("tkt-head-{kind}"),
        _ => kind_key(kind),
    }
}

/// A line of a checklist or of the choices.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Line {
    key: u32,
    text: RwSignal<String>,
    on: bool,
}

#[derive(Clone, Copy)]
struct Piece {
    key: u32,
    kind: &'static str,
    label: RwSignal<String>,
    /// The day, the address, or who or which album by its id.
    value: RwSignal<String>,
    said: RwSignal<Vec<Block>>,
    /// A person's or an album's name.
    name: RwSignal<String>,
    lines: RwSignal<Vec<Line>>,
    files: Files,
}

/// What the form can point at, read when it opens.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Known {
    pub targets: Targets,
    /// (id, name) of the workshops, of Media's albums and of the contacts they see.
    pub workshops: Vec<(String, String)>,
    pub albums: Vec<(String, String)>,
    pub contacts: Vec<(String, String)>,
}

/// A ticket another screen starts: a time some people are free (P7.11), a loan that is late.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Started {
    pub people: Vec<FoundPerson>,
    pub title: String,
    /// "Tue 15 Dec, 14:30 to 18:00".
    pub said: String,
    /// When it is due; empty for no date.
    pub day: String,
    pub from: String,
}

#[derive(Clone, Copy)]
pub struct Form {
    pub open: RwSignal<bool>,
    /// The ticket being changed; empty for a new one.
    pub id: RwSignal<String>,
    pub known: RwSignal<Known>,
    /// Usually one; several from Who's free.
    pub to: RwSignal<Vec<To>>,
    title: RwSignal<String>,
    said: RwSignal<Vec<Block>>,
    /// The words it had when it was opened.
    body_was: RwSignal<String>,
    pieces: RwSignal<Vec<Piece>>,
    dated: RwSignal<bool>,
    due: RwSignal<String>,
    due_time: RwSignal<String>,
    /// "workshop <id>", "album <id>" or "contact <id>", or nothing.
    about: RwSignal<String>,
    /// What it was about when it was opened: kept even when it isn't in the lists.
    about_was: RwSignal<Option<About>>,
    shown: RwSignal<bool>,
    follow: RwSignal<bool>,
    tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// Send was pressed: it goes once its files are there and there is a connection.
    pub waits: RwSignal<bool>,
    pub to_open: RwSignal<bool>,
    parts_open: RwSignal<bool>,
    /// The part whose person is being chosen; none: who the ticket is to.
    person_for: RwSignal<Option<u32>>,
    pub finder: Finder,
    pub loose: RwSignal<Vec<String>>,
    next: StoredValue<u32>,
    owner: StoredValue<Option<Owner>>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            id: RwSignal::new(String::new()),
            known: RwSignal::new(Known::default()),
            to: RwSignal::new(Vec::new()),
            title: RwSignal::new(String::new()),
            said: RwSignal::new(Vec::new()),
            body_was: RwSignal::new(String::new()),
            pieces: RwSignal::new(Vec::new()),
            dated: RwSignal::new(false),
            due: RwSignal::new(String::new()),
            due_time: RwSignal::new(String::new()),
            about: RwSignal::new(String::new()),
            about_was: RwSignal::new(None),
            shown: RwSignal::new(true),
            follow: RwSignal::new(false),
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            waits: RwSignal::new(false),
            to_open: RwSignal::new(false),
            parts_open: RwSignal::new(false),
            person_for: RwSignal::new(None),
            finder: Finder::new(),
            loose: RwSignal::new(Vec::new()),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn key(&self) -> u32 {
        self.next.update_value(|n| *n += 1);
        self.next.get_value()
    }

    /// What is made for the form lives as long as it does, not as long as what is drawn.
    fn keep<T>(&self, make: impl FnOnce() -> T) -> T {
        match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        }
    }

    fn line(&self, text: &str, on: bool) -> Line {
        let key = self.key();
        self.keep(|| Line {
            key,
            text: RwSignal::new(text.into()),
            on,
        })
    }

    fn piece(&self, kind: &'static str) -> Piece {
        let key = self.key();
        let piece = self.keep(|| Piece {
            key,
            kind,
            label: RwSignal::new(String::new()),
            value: RwSignal::new(String::new()),
            said: RwSignal::new(Vec::new()),
            name: RwSignal::new(String::new()),
            lines: RwSignal::new(Vec::new()),
            files: Files::new(),
        });
        if matches!(kind, "checklist" | "choices") {
            piece.lines.set(vec![self.line("", false)]);
        }
        self.pieces.update(|p| p.push(piece));
        piece
    }

    /// Nothing written stays; files `used` by a ticket now aren't thrown away.
    pub fn end(&self, used: bool) {
        for p in self.pieces.get_untracked() {
            p.files.empty(used);
            let ids = p.files.loose.get_untracked();
            self.loose.update(|l| l.extend(ids));
        }
        self.pieces.set(Vec::new());
        self.open.set(false);
        self.id.set(String::new());
        self.to.set(Vec::new());
        self.said.set(Vec::new());
        for s in [
            self.title,
            self.body_was,
            self.due,
            self.due_time,
            self.about,
        ] {
            s.set(String::new());
        }
        self.about_was.set(None);
        self.shown.set(true);
        self.follow.set(false);
        for s in [
            self.dated,
            self.tried,
            self.saving,
            self.waits,
            self.to_open,
            self.parts_open,
        ] {
            s.set(false);
        }
        self.failed.set(None);
    }

    /// A new one: what was half written comes back.
    pub fn add(&self) {
        if !self.id.with_untracked(String::is_empty) {
            self.end(false);
        }
        self.open.set(true);
    }

    pub fn edit(&self, p: &Page) {
        self.end(false);
        self.id.set(p.row.id.clone());
        self.to.set(p.row.to.clone());
        self.title.set(p.row.title.clone());
        self.said.set(p.blocks());
        self.body_was.set(p.body.clone().unwrap_or_default());
        self.dated.set(p.row.due.is_some());
        self.due.set(p.row.due.clone().unwrap_or_default());
        self.due_time
            .set(p.row.due_time.clone().unwrap_or_default());
        self.about.set(
            p.about
                .as_ref()
                .map(|a| format!("{} {}", a.kind, a.id))
                .unwrap_or_default(),
        );
        self.about_was.set(p.about.clone());
        self.shown.set(p.shown);
        self.follow.set(p.follows);
        for x in &p.parts {
            let Some(kind) = KINDS.into_iter().find(|k| *k == x.kind) else {
                continue;
            };
            let piece = self.piece(kind);
            piece.label.set(x.label.clone());
            piece.name.set(x.name.clone());
            piece.value.set(match kind {
                "date" => x.day.clone(),
                "link" => x.url.clone(),
                "person" => x.person.clone(),
                "pictures" => x.album.clone(),
                _ => String::new(),
            });
            if kind == "text" {
                piece.said.set(x.blocks());
            }
            if !x.items.is_empty() {
                piece
                    .lines
                    .set(x.items.iter().map(|i| self.line(&i.text, i.on)).collect());
            }
            if let Some(f) = &x.of {
                let sent = Sent {
                    id: Some(f.id.clone()),
                    size: f.size,
                    ..Sent::default()
                };
                piece.files.push(&f.name, sent);
            }
        }
        self.open.set(true);
    }

    /// A new one, with who it is to and what it says already there.
    pub fn start_with(&self, t: Started) {
        self.end(false);
        self.to.set(
            t.people
                .into_iter()
                .map(|p| To {
                    id: Some(p.id),
                    name: p.name,
                    ..To::default()
                })
                .collect(),
        );
        self.title.set(t.title);
        self.said.set(from_plain(&t.said));
        self.dated.set(!t.day.is_empty());
        self.due.set(t.day);
        self.due_time.set(t.from);
        self.open.set(true);
    }

    /// Debug addresses: Figma's ticket, half written.
    pub fn show(&self, state: &str, p: &Page, me: &str) {
        self.open.set(true);
        if state == "edit" {
            self.edit(p);
            return;
        }
        self.to.set(p.row.to.clone());
        self.title.set(p.row.title.clone());
        self.said.set(p.blocks());
        self.about.set("album a".into());
        self.follow.set(false);
        match state {
            "self" => {
                self.to.set(vec![To {
                    id: Some(me.into()),
                    ..To::default()
                }]);
                self.about.set(String::new());
            }
            "who" => self.to_open.set(true),
            "addpart" => self.parts_open.set(true),
            "due" => {
                self.dated.set(true);
                self.due.set("2026-12-12".into());
            }
            "notitle" => {
                self.title.set(String::new());
                self.tried.set(true);
            }
            "toobig" => {
                let f = self.piece("file").files;
                f.refused.set(Some(("final-run.mp4".into(), 84_000_000.0)));
            }
            "parts" => {
                let list = self.piece("checklist");
                let items = p.parts.first().map(|x| x.items.clone()).unwrap_or_default();
                list.lines
                    .set(items.iter().map(|i| self.line(&i.text, i.on)).collect());
                let sent = Sent {
                    id: Some("f".into()),
                    size: 180_000,
                    ..Sent::default()
                };
                self.piece("file").files.push("Shot list.pdf", sent);
                self.piece("link")
                    .value
                    .set("https://drive.google.com/drive/folders/roboko-2026".into());
            }
            "sending" => self.saving.set(true),
            "notsent" => self.failed.set(Some("D-500".into())),
            _ => {}
        }
    }

    fn going(&self) -> bool {
        self.pieces.with(|p| p.iter().any(|x| x.files.going()))
    }

    fn bad_file(&self) -> bool {
        self.pieces.with(|p| p.iter().any(|x| x.files.failed()))
    }

    /// As it is sent: parts left empty aren't there.
    pub fn written(&self) -> Draft {
        untrack(|| {
            let mut parts = Vec::new();
            for p in self.pieces.get() {
                let mut x = Part {
                    id: format!("p{}", p.key),
                    kind: p.kind.into(),
                    label: p.label.get().trim().into(),
                    ..Part::default()
                };
                let v = p.value.get().trim().to_string();
                let empty = v.is_empty();
                match p.kind {
                    "text" => {
                        x.said = ready(p.said.get());
                        // One this app can't show has nothing to keep it by.
                        x.said.retain(|b| *b != Block::Unknown);
                        if !x.said.is_empty() {
                            // For an app that isn't up to date.
                            x.text = plain(&x.said).chars().take(4000).collect();
                            parts.push(x);
                        }
                        continue;
                    }
                    "date" => x.day = v,
                    "link" => x.url = v,
                    "person" => {
                        x.person = v;
                        x.name = p.name.get();
                    }
                    "pictures" => {
                        x.album = v;
                        x.name = p.name.get();
                    }
                    "file" => {
                        // Each file is a part of its own.
                        for (i, id) in p.files.ids().into_iter().enumerate() {
                            parts.push(Part {
                                id: format!("p{}f{i}", p.key),
                                file: id,
                                ..x.clone()
                            });
                        }
                        continue;
                    }
                    _ => {
                        x.items = p
                            .lines
                            .get()
                            .into_iter()
                            .map(|l| Item {
                                text: l.text.get().trim().into(),
                                on: l.on,
                            })
                            .filter(|i| !i.text.is_empty())
                            .collect();
                        if !x.items.is_empty() {
                            parts.push(x);
                        }
                        continue;
                    }
                }
                if !empty {
                    parts.push(x);
                }
            }
            let dated = self.dated.get();
            let about = self.about.get();
            let about = about.split_once(' ').and_then(|(kind, id)| {
                let known = self.known.get();
                let list = match kind {
                    "workshop" => known.workshops,
                    "contact" => known.contacts,
                    _ => known.albums,
                };
                let name = list.into_iter().find(|(i, _)| i == id).map(|(_, n)| n);
                let was = self.about_was.get().filter(|a| a.id == id);
                Some(About {
                    kind: kind.into(),
                    id: id.into(),
                    name: name.or_else(|| was.map(|a| a.name))?,
                    closed: false,
                })
            });
            let said = ready(self.said.get());
            // A newer app's text isn't written over: its words go back as they came.
            let newer = said.contains(&Block::Unknown);
            Draft {
                id: self.id.get(),
                title: self.title.get().trim().into(),
                body: if newer {
                    self.body_was.get()
                } else {
                    plain(&said).chars().take(8000).collect()
                },
                said: (!newer).then_some(said),
                parts,
                due: if dated { self.due.get() } else { String::new() },
                due_time: if dated {
                    self.due_time.get()
                } else {
                    String::new()
                },
                about,
                shown: self.shown.get(),
                follow: self.follow.get(),
                to: self.to.get(),
            }
        })
    }
}

/// "8 people", or its holder when there is one.
fn holders(lang: Lang, x: &TargetTitle) -> String {
    x.only
        .clone()
        .unwrap_or_else(|| t(lang, "tkt-people-n", Some(&args([("n", x.people.into())]))))
}

fn to_name(lang: Lang, x: &To, me: &str) -> String {
    match (&x.title, &x.id) {
        (Some(_), _) => target_name(lang, x.builtin.as_deref(), &x.name),
        (None, Some(id)) if id == me => t(lang, "tkt-form-yourself", None),
        _ => x.name.clone(),
    }
}

/// Holds every word typed, in any case.
fn holds(said: &str, typed: &str) -> bool {
    let said = said.to_lowercase();
    typed
        .to_lowercase()
        .split_whitespace()
        .all(|w| said.contains(w))
}

#[component]
pub fn TicketForm(
    form: Form,
    phone: bool,
    today: Day,
    #[prop(into)] me: Signal<String>,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_send_file: SendFile,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let new = move || form.id.with(String::is_empty);
    let root = NodeRef::<leptos::html::Div>::new();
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
    let missing = move |bad: bool, key: &'static str| {
        (form.tried.get() && bad).then(|| t(ui.lang.get(), key, None))
    };
    let no_title = Signal::derive(move || {
        missing(
            form.title.with(|s| s.trim().is_empty()),
            "tkt-form-no-title",
        )
    });
    let no_to = move || missing(form.to.with(Vec::is_empty), "tkt-form-no-to");
    let bad_url = |v: &str| {
        let v = v.trim();
        !v.is_empty() && !(v.starts_with("https://") || v.starts_with("http://"))
    };
    let send = Callback::new(move |_| {
        form.tried.set(true);
        let urls = form.pieces.with_untracked(|p| {
            p.iter()
                .any(|x| x.kind == "link" && x.value.with_untracked(|v| bad_url(v)))
        });
        if form.to.with_untracked(Vec::is_empty) {
            focus(".tkt-to .field-box".into(), 30);
        } else if form.title.with_untracked(|s| s.trim().is_empty()) || urls {
            focus("[aria-invalid=\"true\"]".into(), 30);
        } else if untrack(|| form.bad_file()) {
            focus(".of-note-retry .btn".into(), 30);
        } else {
            form.failed.set(None);
            form.waits.set(true);
        }
    });
    Effect::new(move |_| {
        if form.waits.get() && !offline.get() && !form.going() {
            form.waits.set(false);
            if !form.bad_file() {
                on_save.run(());
            }
        }
    });
    let busy = Signal::derive(move || form.saving.get() || form.waits.get() && !offline.get());
    let message =
        move || {
            if offline.get() {
                return Some(view! {
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{tr("tkt-form-waits")}</span>
                </p>
            }.into_any());
            }
            let key = if new() {
                "tkt-form-failed"
            } else {
                "tkt-form-not-saved"
            };
            failure(ui.lang.get(), key, form.failed.get()).map(IntoAny::into_any)
        };

    let choose_person = move |for_part: Option<u32>| {
        form.person_for.set(for_part);
        form.finder.words.set(String::new());
        form.to_open.set(true);
    };
    let to_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        let all: Vec<_> = form
            .to
            .with(|all| all.iter().map(|x| to_name(lang, x, &me.get())).collect());
        match all.len() {
            0..=2 => all.join(comma(lang)),
            n => t(
                lang,
                "tkt-people-n",
                Some(&args([("n", (n as u32).into())])),
            ),
        }
    });

    // Who it is to, or the person of a part.
    let pick = move |x: To| {
        match form.person_for.get_untracked() {
            Some(key) => {
                if let Some(p) = form
                    .pieces
                    .get_untracked()
                    .into_iter()
                    .find(|p| p.key == key)
                {
                    p.value.set(x.id.unwrap_or_default());
                    p.name.set(x.name);
                }
            }
            None => form.to.set(vec![x]),
        }
        form.to_open.set(false);
    };
    let who_rows = move || {
        let lang = ui.lang.get();
        let typed = form.finder.words.get();
        let for_part = form.person_for.get().is_some();
        let known = form.known.with(|k| k.targets.clone());
        let row = move |title: String, caption: Option<String>, x: To| {
            let go = Callback::new(move |_| pick(x.clone()));
            match caption {
                Some(c) => {
                    view! { <ListRow title=title caption=c end=RowEnd::Chevron on_click=go /> }
                        .into_any()
                }
                None => {
                    view! { <ListRow title=title end=RowEnd::Chevron on_click=go /> }.into_any()
                }
            }
        };
        let yourself = t(lang, "tkt-form-yourself", None);
        let own = holds(&yourself, &typed).then(|| {
            let x = To {
                id: Some(me.get()),
                name: yourself.clone(),
                ..To::default()
            };
            view! { <ListCard>{row(yourself.clone(), None, x)}</ListCard> }
        });
        let titles: Vec<_> = known
            .titles
            .iter()
            .filter(|_| !for_part)
            .map(|x| (target_name(lang, x.builtin.as_deref(), &x.name), x.clone()))
            .filter(|(said, x)| holds(&format!("{said} {}", x.name), &typed))
            .collect();
        let titles = (!titles.is_empty()).then(|| view! {
            <h3 class="t-label">{tr("tkt-form-titles")}</h3>
            <ListCard>{titles.into_iter().map(|(said, x)| {
                let line = holders(lang, &x);
                row(said, Some(line), To { title: Some(x.id), name: x.name, builtin: x.builtin, ..To::default() })
            }).collect_view()}</ListCard>
        });
        let may = known.person || for_part;
        let found = if may {
            form.finder.found.get()
        } else {
            Vec::new()
        };
        let people = (!found.is_empty()).then(|| {
            view! {
                <h3 class="t-label">{tr("tkt-form-people")}</h3>
                <ListCard>{found.into_iter().map(|p| {
                    let user = found_under(lang, &p);
                    row(p.name.clone(), user, To { id: Some(p.id), name: p.name, ..To::default() })
                }).collect_view()}</ListCard>
            }
        });
        let nobody = (form.finder.none.get() && titles.is_none() && own.is_none())
            .then(|| view! { <p class="t-body" role="status">{tr("tg-none")}</p> });
        view! { {own}{titles}{people}{nobody} }
    };

    // On PC they are chosen under their field (288:36256), on a phone in a sheet.
    let who_under = move |of: Option<u32>| {
        let shown = Memo::new(move |_| !phone && form.to_open.get() && form.person_for.get() == of);
        let panel = NodeRef::<leptos::html::Div>::new();
        Effect::new(move |_| {
            use wasm_bindgen::JsCast;
            let Some(el) = panel.get() else { return };
            let _ = lift(&el);
            let field = el.query_selector(".menu-search").ok().flatten();
            if let Some(i) = field.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = i.focus();
            }
        });
        // Its place was measured in the window as it was.
        let resized = window_event_listener(leptos::ev::resize, move |_| {
            if shown.try_get_untracked() == Some(true) {
                form.to_open.set(false);
            }
        });
        on_cleanup(move || resized.remove());
        let close = move || {
            use wasm_bindgen::JsCast;
            let field = panel
                .get_untracked()
                .and_then(|el| el.closest(".menu-anchor").ok().flatten())
                .and_then(|el| el.query_selector("button").ok().flatten());
            if let Some(b) = field.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = b.focus();
            }
            form.to_open.set(false);
        };
        view! {
            <Show when=move || shown.get()>
                <div class="menu-away" on:click=move |_| close() on:wheel=move |ev| ev.prevent_default()></div>
                <div class="menu menu-wide menu-searching tkt-who" role="group" aria-label=tr("tkt-form-to") node_ref=panel
                    on:keydown=move |ev| if ev.key() == "Escape" {
                        ev.prevent_default();
                        ev.stop_propagation();
                        close();
                    }>
                    <input class="menu-search t-body" type="search" autocomplete="off"
                        placeholder=tr("tkt-form-search") aria-label=tr("tkt-form-search")
                        prop:value=move || form.finder.words.get()
                        on:input=move |ev| form.finder.words.set(event_target_value(&ev)) />
                    {who_rows}
                </div>
            </Show>
        }
    };

    let files = move |p: Piece| {
        let input = NodeRef::<leptos::html::Input>::new();
        let on_pick = move |_| {
            let Some(i) = input.get_untracked() else {
                return;
            };
            if let Some(all) = i.files() {
                for f in (0..all.length()).filter_map(|n| all.get(n)) {
                    p.files.add(f, on_send_file);
                }
            }
            i.set_value("");
        };
        view! {
            <FileNote files=p.files on_send=on_send_file />
            <FileRows files=p.files />
            <Button label=tr("tkt-add-file") kind=ButtonKind::Secondary
                on_click=Callback::new(move |_| if let Some(i) = input.get_untracked() { i.click() }) />
            <input type="file" hidden multiple node_ref=input on:change=on_pick />
        }
    };
    let lines = move |p: Piece| {
        let label = move |key: &'static str, l: Line| {
            Signal::derive(move || {
                let n = p
                    .lines
                    .with(|all| all.iter().position(|x| x.key == l.key))
                    .unwrap_or(0)
                    + 1;
                t(ui.lang.get(), key, Some(&args([("n", (n as u32).into())])))
            })
        };
        let add = move || {
            let l = form.line("", false);
            p.lines.update(|all| all.push(l));
            focus(format!("[data-line=\"{}\"] input", l.key), 30);
        };
        view! {
            <ul class="tkt-lines">
                <For each=move || p.lines.get() key=|l| l.key let:l>
                    <li class="tkt-line" data-line=l.key on:keydown=move |ev| if ev.key() == "Enter" { ev.prevent_default(); add() }>
                        <TextField label=label("tkt-part-item", l) value=l.text autocomplete="off" />
                        <IconButton icon=Icon::Close label=label("tkt-part-remove-item", l)
                            on_click=Callback::new(move |_| p.lines.update(|all| all.retain(|x| x.key != l.key))) />
                    </li>
                </For>
            </ul>
            <Button label=tr("tkt-part-add-item") kind=ButtonKind::Quiet on_click=Callback::new(move |_| add()) />
        }
    };
    let move_piece = move |key: u32, by: i32| {
        form.pieces.update(|all| {
            if let Some(i) = all.iter().position(|x| x.key == key) {
                let to = i as i32 + by;
                if (0..all.len() as i32).contains(&to) {
                    all.swap(i, to as usize);
                }
            }
        });
    };
    let piece = move |p: Piece| {
        let kind = Signal::derive(move || t(ui.lang.get(), &head_key(p.kind), None));
        let field = match p.kind {
            "text" => view! { <RichText label=tr("tkt-form-text") value=p.said files=None /> }.into_any(),
            "date" => {
                let open = RwSignal::new(false);
                let (a, b, c) = (RwSignal::new(String::new()), RwSignal::new(String::new()), RwSignal::new("date"));
                let shown = Signal::derive(move || day_said(ui.lang.get(), &p.value.get(), today));
                view! {
                    <PickBox label=tr("tkt-part-date") shown=shown on_click=Callback::new(move |_| open.set(true)) />
                    <DateTimeSheet open=open day=p.value starts=a ends=b marked=Signal::stored(Vec::new()) focus=c day_only=true />
                }
                .into_any()
            }
            "link" => {
                let error = Signal::derive(move || missing(p.value.with(|v| bad_url(v)), "tkt-part-bad-url"));
                view! { <TextField label=tr("tkt-part-url") value=p.value error=error kind="url" inputmode="url" autocomplete="off" /> }.into_any()
            }
            "person" => view! {
                <div class="menu-anchor menu-anchor-wide">
                    <PickBox label=tr("tkt-part-person") shown=p.name on_click=Callback::new(move |_| choose_person(Some(p.key))) />
                    {who_under(Some(p.key))}
                </div>
            }
            .into_any(),
            "pictures" => {
                let options = Signal::derive(move || {
                    form.known.with(|k| k.albums.iter().map(|(v, l)| SelectOption { value: v.clone(), label: l.clone() }).collect::<Vec<_>>())
                });
                Effect::new(move |_| {
                    let id = p.value.get();
                    if let Some(n) = form.known.with(|k| k.albums.iter().find(|(i, _)| *i == id).map(|(_, n)| n.clone())) {
                        p.name.set(n);
                    }
                });
                view! { <Select label=tr("tkt-album") options=options value=p.value /> }.into_any()
            }
            "file" => files(p).into_any(),
            _ => lines(p).into_any(),
        };
        view! {
            <section class="ct-part tkt-piece" data-piece=p.key>
                <div class="ct-part-head">
                    // Its handle: the arrow keys move it, and it is dragged over its neighbours.
                    <button type="button" class="tkt-handle" aria-label=move || t(ui.lang.get(), "tkt-part-move", Some(&args([("kind", kind.get().into())])))
                        on:keydown=move |ev| {
                            let by = match ev.key().as_str() { "ArrowUp" => -1, "ArrowDown" => 1, _ => return };
                            ev.prevent_default();
                            move_piece(p.key, by);
                            focus(format!("[data-piece=\"{}\"] .tkt-handle", p.key), 30);
                        }
                        on:pointerdown=move |ev| {
                            use wasm_bindgen::JsCast;
                            ev.prevent_default();
                            if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                let _ = el.set_pointer_capture(ev.pointer_id());
                            }
                        }
                        on:pointermove=move |ev| if ev.buttons() & 1 == 1 {
                            let y = f64::from(ev.client_y());
                            let Some(r) = root.get_untracked() else { return };
                            let Ok(all) = r.query_selector_all("[data-piece]") else { return };
                            use wasm_bindgen::JsCast;
                            let boxes: Vec<_> = (0..all.length())
                                .filter_map(|i| all.get(i)?.dyn_into::<web_sys::Element>().ok())
                                .map(|e| e.get_bounding_client_rect())
                                .collect();
                            let at = form.pieces.with_untracked(|v| v.iter().position(|x| x.key == p.key)).unwrap_or(0);
                            // Past the middle of the one before or after: they change places.
                            if at > 0 && boxes.get(at - 1).is_some_and(|b| y < b.top() + b.height() / 2.0) {
                                move_piece(p.key, -1);
                            } else if boxes.get(at + 1).is_some_and(|b| y > b.top() + b.height() / 2.0) {
                                move_piece(p.key, 1);
                            }
                        }>
                        <IconView icon=Icon::Drag size=20 />
                    </button>
                    <h3 class="t-label">{kind}</h3>
                    <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        p.files.empty(false);
                        let ids = p.files.loose.get_untracked();
                        form.loose.update(|l| l.extend(ids));
                        form.pieces.update(|all| all.retain(|x| x.key != p.key));
                    }) />
                </div>
                <TextField label=tr("tkt-part-name") value=p.label autocomplete="off" />
                {field}
            </section>
        }
    };
    let add_piece = Callback::new(move |kind: &'static str| {
        form.parts_open.set(false);
        let p = form.piece(kind);
        // Once the sheet is gone.
        focus(format!("[data-piece=\"{}\"] input", p.key), 200);
    });

    let (day_open, time_open) = (RwSignal::new(false), RwSignal::new(false));
    let (ends, focus_day, focus_time) = (
        RwSignal::new(String::new()),
        RwSignal::new("date"),
        RwSignal::new("start"),
    );
    Effect::new(move |_| {
        // Switched on, it starts on tomorrow.
        if form.dated.get() && form.due.with_untracked(String::is_empty) {
            form.due.set(today.add_days(1).iso());
        }
    });
    let due_shown = Signal::derive(move || day_said(ui.lang.get(), &form.due.get(), today));
    let time_shown = Signal::derive(move || {
        let at = form.due_time.get();
        if at.is_empty() {
            t(ui.lang.get(), "tkt-form-no-time", None)
        } else {
            at
        }
    });
    let abouts = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut out = vec![SelectOption {
            value: String::new(),
            label: t(lang, "tkt-form-nothing", None),
        }];
        let known = form.known.get();
        let was = form
            .about_was
            .get()
            .map(|a| (format!("{} {}", a.kind, a.id), a.name));
        let all = known
            .workshops
            .into_iter()
            .map(|(i, n)| (format!("workshop {i}"), n));
        let all: Vec<_> = all
            .chain(
                known
                    .albums
                    .into_iter()
                    .map(|(i, n)| (format!("album {i}"), n)),
            )
            .chain(
                known
                    .contacts
                    .into_iter()
                    .map(|(i, n)| (format!("contact {i}"), n)),
            )
            .collect();
        if let Some(w) = was.filter(|w| !all.iter().any(|a| a.0 == w.0)) {
            out.push(SelectOption {
                value: w.0,
                label: w.1,
            });
        }
        out.extend(
            all.into_iter()
                .map(|(value, label)| SelectOption { value, label }),
        );
        out
    });
    let about_open = RwSignal::new(false);
    let about_pairs = Signal::derive(move || {
        let all = abouts.get().into_iter().map(|o| (o.value, o.label));
        all.collect::<Vec<_>>()
    });
    let about_shown = Signal::derive(move || {
        let now = form.about.get();
        abouts
            .get()
            .into_iter()
            .find(|o| o.value == now)
            .map(|o| o.label)
            .unwrap_or_default()
    });
    let mine = move || {
        let me = me.get();
        form.to
            .with(|all| !all.is_empty() && all.iter().all(|x| x.id.as_deref() == Some(me.as_str())))
    };
    let label = Signal::derive(move || {
        t(
            ui.lang.get(),
            if new() && !mine() {
                "tkt-send"
            } else {
                "profile-save"
            },
            None,
        )
    });
    let go = move || view! { <Button label=label busy=busy disabled=Signal::derive(move || form.waits.get() && offline.get()) on_click=send /> };
    let heading = Signal::derive(move || {
        t(
            ui.lang.get(),
            if new() && mine() {
                "tkt-note"
            } else if new() {
                "tkt-form-new"
            } else {
                "tkt-form-edit"
            },
            None,
        )
    });
    view! {
        <div class="ct-form tkt-form" class:ct-form-phone=phone node_ref=root>
            // What went wrong comes first (288:34762).
            {message}
            <h2 class=if phone { "t-title" } else { "t-title ct-form-title" }>{heading}</h2>
            <div class="tkt-to">
                <div class="menu-anchor menu-anchor-wide">
                    <PickBox label=tr("tkt-form-to-must") shown=to_shown on_click=Callback::new(move |_| choose_person(None)) />
                    {who_under(None)}
                </div>
                {move || no_to().map(|e| view! { <p class="field-note field-note-error t-caption" role="alert">{e}</p> })}
            </div>
            <TextField label=tr("tkt-form-title-must") value=form.title error=no_title autocomplete="off" />
            <RichText label=tr("tkt-form-text") value=form.said files=None />
            <For each=move || form.pieces.get() key=|p| p.key let:p>{piece(p)}</For>
            <Button label=tr("tkt-form-add-part") kind=ButtonKind::Secondary on_click=Callback::new(move |_| form.parts_open.set(true)) />
            <ListCard><ListRow title=tr("tkt-form-due") end=RowEnd::Switch(form.dated) /></ListCard>
            <Show when=move || form.dated.get()>
                <div class="tkt-when-row">
                    <PickBox label=tr("tkt-due") shown=due_shown on_click=Callback::new(move |_| day_open.set(true)) />
                    <PickBox label=tr("tkt-form-time") shown=time_shown on_click=Callback::new(move |_| time_open.set(true)) />
                </div>
            </Show>
            <ListCard>
                <div class="menu-anchor menu-anchor-wide">
                    <ListRow title=tr("tkt-about") caption=about_shown end=RowEnd::Chevron
                        on_click=Callback::new(move |_| about_open.set(true)) />
                    <ChoiceMenu title=tr("tkt-about") options=about_pairs value=form.about open=about_open phone=phone
                        wide=true search=tr("tkt-about-search") still=true />
                </div>
                // A note to oneself is nobody else's to see or follow.
                <Show when=move || !mine()>
                    <ListRow title=tr("tkt-shown") end=RowEnd::Switch(form.shown) />
                    <ListRow title=tr("tkt-form-follow") end=RowEnd::Switch(form.follow) />
                </Show>
            </ListCard>
            {if phone {
                view! { <div class="ct-form-bar">{go()}</div> }.into_any()
            } else {
                view! {
                    <div class="ct-form-end">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=busy on_click=Callback::new(move |_| form.end(false)) />
                        {go()}
                    </div>
                }
                .into_any()
            }}
            <DateTimeSheet open=day_open day=form.due starts=RwSignal::new(String::new()) ends=ends
                marked=Signal::stored(Vec::new()) focus=focus_day day_only=true />
            <DateTimeSheet open=time_open day=form.due starts=form.due_time ends=ends
                marked=Signal::stored(Vec::new()) focus=focus_time single=true />
            <Sheet open=form.parts_open title=tr("tkt-form-add-part") form=true wide=true>
                <div class="ct-sheet">
                    <ListCard>
                        {KINDS.map(|k| view! {
                            <ListRow title=Signal::derive(move || t(ui.lang.get(), &kind_key(k), None)) end=RowEnd::Chevron
                                on_click=Callback::new(move |_| add_piece.run(k)) />
                        }).collect_view()}
                    </ListCard>
                </div>
            </Sheet>
            {phone.then(|| view! {
                <Sheet open=form.to_open title=tr("tkt-form-to") form=true wide=true>
                    <div class="ct-sheet tkt-who">
                        <TextField label=tr("tkt-form-search") value=form.finder.words autocomplete="off" />
                        {who_rows}
                    </div>
                </Sheet>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::tasks::Row;

    #[test]
    fn empty_parts_are_left_out_and_a_note_goes_to_oneself() {
        Owner::new().with(|| {
            let form = Form::new();
            form.title.set(" Back up ".into());
            form.to.set(vec![To {
                id: Some("me".into()),
                ..To::default()
            }]);
            form.piece("text");
            let list = form.piece("checklist");
            list.lines
                .set(vec![form.line("The podium", false), form.line("  ", false)]);
            form.due.set("2026-12-12".into());
            let d = form.written();
            assert_eq!(d.title, "Back up");
            assert_eq!(d.parts.len(), 1);
            assert_eq!(d.parts[0].items.len(), 1);
            assert_eq!(d.due, "", "its switch is off");
        });
    }

    #[test]
    fn text_goes_formatted_with_its_words() {
        Owner::new().with(|| {
            let form = Form::new();
            let page = Page {
                body: Some("One\nTwo".into()),
                ..Page::default()
            };
            form.edit(&page);
            form.piece("text");
            form.piece("text").said.set(from_plain("Three"));
            let d = form.written();
            assert_eq!(d.said, Some(from_plain("One\nTwo")));
            assert_eq!(d.body, "One\nTwo");
            assert_eq!(d.parts.len(), 1, "an empty one isn't there");
            assert_eq!(d.parts[0].text, "Three");
            form.said.set(vec![Block::Unknown]);
            let d = form.written();
            assert_eq!((d.said, d.body.as_str()), (None, "One\nTwo"));
        });
    }

    #[test]
    fn a_time_found_goes_to_everyone_it_suits() {
        Owner::new().with(|| {
            let form = Form::new();
            let one = |id: &str| FoundPerson {
                id: id.into(),
                name: id.into(),
                username: None,
                ..Default::default()
            };
            form.start_with(Started {
                title: String::new(),
                people: vec![one("a"), one("b"), one("c")],
                said: "Tue 15 Dec, 14:30 to 18:00".into(),
                day: "2026-12-15".into(),
                from: "14:30".into(),
            });
            let d = form.written();
            assert_eq!(d.to.len(), 3);
            assert_eq!(
                (d.due.as_str(), d.due_time.as_str()),
                ("2026-12-15", "14:30")
            );
        });
    }

    #[test]
    fn what_is_changed_comes_back_whole() {
        Owner::new().with(|| {
            let form = Form::new();
            let page = Page {
                row: Row {
                    id: "t".into(),
                    title: "Tripod".into(),
                    due: Some("2026-12-12".into()),
                    ..Row::default()
                },
                parts: vec![
                    Part {
                        id: "a".into(),
                        kind: "link".into(),
                        url: "https://a.dz".into(),
                        ..Part::default()
                    },
                    Part {
                        id: "b".into(),
                        kind: "checklist".into(),
                        items: vec![Item {
                            text: "One".into(),
                            on: true,
                        }],
                        ..Part::default()
                    },
                ],
                about: Some(About {
                    kind: "workshop".into(),
                    id: "w".into(),
                    name: "Arduino".into(),
                    closed: false,
                }),
                ..Page::default()
            };
            form.edit(&page);
            let d = form.written();
            assert_eq!((d.id.as_str(), d.due.as_str()), ("t", "2026-12-12"));
            assert_eq!(d.parts[0].url, "https://a.dz");
            assert!(d.parts[1].items[0].on, "what was ticked stays ticked");
            assert_eq!(d.about, page.about);
        });
    }

    #[test]
    fn finds_by_every_word() {
        assert!(holds("Head of media", "med hea"));
        assert!(!holds("Head of media", "logistics"));
    }
}
