//! P6.05 The achievement editor (phone 188:38668, PC 188:31959): only the competition is asked
//! for (R78). Beside it on PC, the head of its page as people see it.

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::achievements::{Asked, Choices, Draft, Mate, Page, Part, Poster, Shot, file_key};
use wameedh_supa::audience::AudienceRule;
use wameedh_supa::people::Catalogue;
use wameedh_supa::text::Block;
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RichText, RowEnd, SectionHeader,
    Select, SelectOption, Sheet, TextArea, TextField, sending, too_big,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::achievements::{Shots, Shown, full_line};
use crate::screens::audience::{AudienceEditor, AudiencePane, OnlySee, unfinished};
use crate::screens::certificate_design::size_words;
use crate::screens::logistics_words::new_id;
use crate::screens::media::length;
use crate::screens::no_posts::Finder;
use crate::screens::project_form::seen_by;
use crate::screens::session_files::{AttachFiles, ContentForm, Going};
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::task_words::{day as said_day, say};
use crate::screens::ticket::failure;
use crate::screens::ticket_words::found_under;
use crate::screens::upload_media::size_text;
use crate::screens::workshop_editor::AudienceForm;
use crate::shared::load::{Load, load_error};

pub const COVERS: usize = 3;
pub const MOMENTS: usize = 100;
/// The media team's artwork, as the server takes it.
pub const POSTER_LIMIT: u64 = 50_000_000;
const POSTER_KINDS: [&str; 3] = ["image/png", "image/jpeg", "application/pdf"];

/// Where a picture goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spot {
    Cover,
    /// In place of the first cover.
    First,
    Moment,
}

/// A picture or a video of it, and how its file is doing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotRow {
    pub key: u32,
    pub of: Shot,
    pub going: Going,
}

/// A part added to it, as it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Piece {
    Text {
        title: RwSignal<String>,
        body: RwSignal<Vec<Block>>,
    },
    Fact {
        label: RwSignal<String>,
        value: RwSignal<String>,
    },
}

/// What the line under the head says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Published,
    Saved,
    /// It wasn't published, or not saved, with the code.
    NotPublished(String),
    NotSaved(String),
    /// What is wrong with a file.
    Wrong(String),
}

/// The poster on its way: its name, and how much is there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sent {
    pub name: String,
    pub sent: u64,
    pub of: u64,
}

#[derive(Clone, Copy)]
pub struct AchievementForm {
    pub open: RwSignal<bool>,
    /// A new one's is made here: asked twice, it is made once.
    pub id: RwSignal<String>,
    /// It is in the list already, as a draft or for everyone.
    pub there: RwSignal<bool>,
    pub public: RwSignal<bool>,
    called: RwSignal<String>,
    pub event: RwSignal<String>,
    pub result: RwSignal<String>,
    pub day: RwSignal<String>,
    pub location: RwSignal<String>,
    pub strong: RwSignal<String>,
    pub about: RwSignal<String>,
    /// The media team's own artwork instead of the cover and the title.
    pub custom: RwSignal<bool>,
    pub poster: RwSignal<Option<Poster>>,
    pub poster_going: RwSignal<Option<Sent>>,
    pub covers: RwSignal<Vec<ShotRow>>,
    pub moments: RwSignal<Vec<ShotRow>>,
    pub parts: RwSignal<Vec<(u32, Piece)>>,
    pub team: RwSignal<Vec<Mate>>,
    pub project: RwSignal<String>,
    pub repository: RwSignal<String>,
    pub files: ContentForm,
    /// Opens the files' own sheet from Add a part: on a link when `true`.
    pub files_asked: RwSignal<Option<bool>>,
    pub audience: AudienceForm,
    pub who_open: RwSignal<bool>,
    who_was: StoredValue<AudienceRule>,
    pub finder: Finder,
    /// The one of the team being changed.
    pub mate: RwSignal<Option<usize>>,
    /// The picture being changed.
    pub shot: RwSignal<Option<u32>>,
    pub choices: RwSignal<Load<Choices>>,
    /// Media's window, for this.
    pub choosing: RwSignal<Option<Spot>>,
    pub choose_open: RwSignal<bool>,
    pub asked: RwSignal<Option<Asked>>,
    pub ask_open: RwSignal<bool>,
    pub ask_what: RwSignal<String>,
    pub ask_day: RwSignal<String>,
    pub ask_busy: RwSignal<bool>,
    pub ask_failed: RwSignal<Option<String>>,
    pub delete_open: RwSignal<bool>,
    pub tried: RwSignal<bool>,
    /// Being saved: to publish it, or as it is.
    pub saving: RwSignal<Option<bool>>,
    pub note: RwSignal<Option<Note>>,
    /// A member's project (P6.21) and its kind; none: a result.
    pub work: RwSignal<Option<String>>,
    /// Its text, over the parts that are added.
    pub body: RwSignal<Vec<Block>>,
    was: RwSignal<Option<Draft>>,
    keys: StoredValue<u32>,
    /// Where what is added to it lives: the section, not the button that added it.
    owner: StoredValue<Option<Owner>>,
}

impl AchievementForm {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        let off = || RwSignal::new(false);
        Self {
            open: off(),
            id: text(),
            there: off(),
            public: off(),
            called: text(),
            event: text(),
            result: text(),
            day: text(),
            location: text(),
            strong: text(),
            about: text(),
            custom: off(),
            poster: RwSignal::new(None),
            poster_going: RwSignal::new(None),
            covers: RwSignal::new(Vec::new()),
            moments: RwSignal::new(Vec::new()),
            parts: RwSignal::new(Vec::new()),
            team: RwSignal::new(Vec::new()),
            project: text(),
            repository: text(),
            files: ContentForm::new(),
            files_asked: RwSignal::new(None),
            audience: AudienceForm::new(),
            who_open: off(),
            who_was: StoredValue::new(AudienceRule::default()),
            finder: Finder::new(),
            mate: RwSignal::new(None),
            shot: RwSignal::new(None),
            choices: RwSignal::new(Load::Loading),
            choosing: RwSignal::new(None),
            choose_open: off(),
            asked: RwSignal::new(None),
            ask_open: off(),
            ask_what: text(),
            ask_day: text(),
            ask_busy: off(),
            ask_failed: RwSignal::new(None),
            delete_open: off(),
            tried: off(),
            saving: RwSignal::new(None),
            note: RwSignal::new(None),
            work: RwSignal::new(None),
            body: RwSignal::new(Vec::new()),
            was: RwSignal::new(None),
            keys: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn key(&self) -> u32 {
        self.keys
            .try_update_value(|k| {
                *k += 1;
                *k
            })
            .unwrap_or_default()
    }

    pub fn piece(&self, p: Part) -> Option<(u32, Piece)> {
        let owner = self.owner.get_value()?;
        let made = owner.with(|| match p {
            Part::Text { title, body } => Some(Piece::Text {
                title: RwSignal::new(title),
                body: RwSignal::new(body),
            }),
            Part::Fact { label, value } => Some(Piece::Fact {
                label: RwSignal::new(label),
                value: RwSignal::new(value),
            }),
            Part::Unknown => None,
        })?;
        Some((self.key(), made))
    }

    fn fill(&self, p: &Page, new: bool) {
        let text = |v: &Option<String>| v.clone().unwrap_or_default();
        self.id.set(if new { new_id() } else { p.row.id.clone() });
        self.there.set(!new);
        self.public.set(!new && !p.row.draft);
        self.called.set(p.row.event.clone());
        self.event.set(p.row.event.clone());
        self.result.set(text(&p.row.result));
        self.day.set(text(&p.row.day));
        self.location.set(text(&p.location));
        self.strong.set(text(&p.strong));
        self.about.set(text(&p.about));
        self.custom.set(p.row.poster.is_some());
        self.poster.set(p.row.poster.clone());
        self.poster_going.set(None);
        let rows = |v: &[Shot]| {
            v.iter()
                .map(|s| ShotRow {
                    key: self.key(),
                    of: s.clone(),
                    going: Going::There,
                })
                .collect::<Vec<_>>()
        };
        let work = p.row.work.is_some();
        self.work.set(p.row.work.clone());
        // A project has one list of pictures, and its text before the parts that were added.
        let (covers, moments) = if work {
            let all = p.covers.iter().chain(&p.moments).cloned().collect();
            (Vec::new(), all)
        } else {
            (p.covers.clone(), p.moments.clone())
        };
        self.covers.set(rows(&covers));
        self.moments.set(rows(&moments));
        let body = p.parts.first().and_then(|x| match x {
            Part::Text { title, body } if work && title.is_empty() => Some(body.clone()),
            _ => None,
        });
        let after = usize::from(body.is_some());
        self.body.set(body.unwrap_or_default());
        self.parts.set(
            p.parts
                .iter()
                .skip(after)
                .filter_map(|x| self.piece(x.clone()))
                .collect(),
        );
        self.team.set(p.team.clone());
        self.project.set(text(&p.row.project));
        self.repository.set(text(&p.repository));
        self.files.fill(None, Some(p.files.clone()));
        let rule = p.audience.clone().unwrap_or_else(|| {
            let mut r = AudienceRule::default();
            r.see.mode = "anyone".into();
            r
        });
        self.audience.rule.set(rule);
        self.audience.count.set(None);
        self.audience.failed.set(None);
        self.finder.words.set(String::new());
        self.mate.set(None);
        self.shot.set(None);
        self.choosing.set(None);
        self.asked.set(p.asked.clone());
        self.ask_what.set(String::new());
        self.ask_day.set(String::new());
        self.ask_failed.set(None);
        self.saving.set(None);
        self.note.set(None);
        for s in [
            self.who_open,
            self.choose_open,
            self.ask_open,
            self.ask_busy,
            self.delete_open,
            self.tried,
        ] {
            s.set(false);
        }
        self.keep();
        self.open.set(true);
    }

    pub fn add(&self) {
        self.fill(&Page::default(), true);
    }

    /// A member's project.
    pub fn add_work(&self) {
        let mut p = Page::default();
        p.row.work = Some(String::new());
        self.fill(&p, true);
    }

    pub fn edit(&self, p: &Page) {
        self.fill(p, false);
    }

    /// What is written is what is saved.
    pub fn keep(&self) {
        self.was.set(Some(untrack(|| self.written())));
        self.called.set(self.event.get_untracked().trim().into());
    }

    pub fn changed(&self) -> bool {
        self.was
            .with(|w| w.as_ref().is_some_and(|w| *w != self.written()))
    }

    pub fn is_sending(&self) -> bool {
        let goes = |v: &Vec<ShotRow>| v.iter().any(|r| matches!(r.going, Going::Sending(_)));
        self.poster_going.with(Option::is_some)
            || self.covers.with(goes)
            || self.moments.with(goes)
            || self.files.is_sending()
    }

    pub fn written(&self) -> Draft {
        let text = |s: RwSignal<String>| s.with(|v| v.trim().to_string());
        let shots = |v: RwSignal<Vec<ShotRow>>| {
            v.with(|v| {
                v.iter()
                    .filter(|r| r.going == Going::There)
                    .map(|r| r.of.clone())
                    .collect::<Vec<_>>()
            })
        };
        self.files.files.track();
        let work = self.work.get();
        let (mut covers, mut moments) = (shots(self.covers), shots(self.moments));
        let body = self.body.get();
        let text_first = (work.is_some() && !body.is_empty()).then(|| Part::Text {
            title: String::new(),
            body,
        });
        if work.is_some() && !moments.is_empty() {
            covers = vec![moments.remove(0)];
        }
        Draft {
            id: self.id.get(),
            event: text(self.event),
            result: text(self.result),
            day: self.day.get(),
            location: text(self.location),
            strong: text(self.strong),
            about: text(self.about),
            poster: self
                .poster
                .get()
                .filter(|_| self.custom.get())
                .map(|p| p.file),
            project: text(self.project),
            repository: whole_link(&text(self.repository)),
            files: self.files.attached(),
            parts: self.parts.with(|v| {
                let added = v.iter().map(|(_, p)| match p {
                    Piece::Text { title, body } => Part::Text {
                        title: title.get(),
                        body: body.get(),
                    },
                    Piece::Fact { label, value } => Part::Fact {
                        label: label.get(),
                        value: value.get(),
                    },
                });
                text_first.into_iter().chain(added).collect()
            }),
            audience: self.audience.rule.get(),
            covers,
            moments,
            team: self.team.get(),
            work,
        }
    }

    fn shots_of(&self, at: Spot) -> RwSignal<Vec<ShotRow>> {
        match at {
            Spot::Moment => self.moments,
            _ => self.covers,
        }
    }

    /// How many more fit there.
    fn room(&self, at: Spot) -> usize {
        match at {
            Spot::First => 1,
            Spot::Cover => COVERS.saturating_sub(self.covers.with(Vec::len)),
            Spot::Moment => MOMENTS.saturating_sub(self.moments.with(Vec::len)),
        }
    }

    /// Puts one in its place; its key.
    pub fn put(&self, at: Spot, of: Shot, going: Going) -> u32 {
        let row = ShotRow {
            key: self.key(),
            of,
            going,
        };
        let key = row.key;
        self.shots_of(at).update(|v| match (at, v.first_mut()) {
            (Spot::First, Some(first)) => *first = row,
            _ => v.push(row),
        });
        key
    }

    /// Says something about one still there. Whether it still was.
    pub fn say(&self, key: u32, f: impl Fn(&mut ShotRow)) -> bool {
        [self.covers, self.moments].into_iter().any(|list| {
            list.with_untracked(|v| v.iter().any(|r| r.key == key))
                && list
                    .try_update(|v| {
                        if let Some(r) = v.iter_mut().find(|r| r.key == key) {
                            f(r);
                        }
                    })
                    .is_some()
        })
    }

    pub fn take_out(&self, key: u32) {
        for list in [self.covers, self.moments] {
            if list.with_untracked(|v| v.iter().any(|r| r.key == key)) {
                list.update(|v| v.retain(|r| r.key != key));
            }
        }
    }

    pub fn choose(&self, at: Spot) {
        self.choosing.set(Some(at));
        self.choose_open.set(true);
    }

    /// Puts somebody in the team; whether they are new there.
    pub fn put_in(&self, m: Mate) -> bool {
        self.finder.words.set(String::new());
        let there = self.team.with_untracked(|v| {
            v.iter()
                .any(|x| x.id == m.id && (x.id.is_some() || x.name == m.name))
        });
        if !there {
            self.team.update(|v| v.push(m));
        }
        !there
    }

    fn join(&self, m: Mate) {
        if self.put_in(m) {
            // What they did is asked at once.
            self.mate.set(Some(self.team.with_untracked(Vec::len) - 1));
        }
    }
}

#[derive(Clone, Copy)]
pub struct FormActs {
    /// To publish it, or as a draft.
    pub save: Callback<bool>,
    pub back: Callback<()>,
    /// A cover or a moment: where, and the file.
    pub send: Callback<(Spot, web_sys::File)>,
    pub send_poster: Callback<web_sys::File>,
    /// A file or a link of its list: the row it has, and the file.
    pub attach: Callback<(u32, web_sys::File)>,
    /// Reads what Media has.
    pub choices: Callback<()>,
    pub ask: Callback<()>,
    pub delete: Callback<()>,
}

/// The first file chosen in an input, which can be chosen again after.
pub fn chosen(input: NodeRef<html::Input>) -> Vec<web_sys::File> {
    let Some(i) = input.get_untracked() else {
        return Vec::new();
    };
    let all = i
        .files()
        .map(|l| (0..l.length()).filter_map(|k| l.get(k)).collect())
        .unwrap_or_default();
    i.set_value("");
    all
}

pub const PARTS: [(&str, &str, Icon); 7] = [
    ("text", "ach-part-text", Icon::Text),
    ("fact", "ach-part-fact", Icon::At),
    ("link", "ach-part-link", Icon::Link),
    ("file", "ach-part-file", Icon::Calendar),
    ("person", "ach-part-person", Icon::People),
    ("pictures", "ach-part-pictures", Icon::Image),
    ("video", "ach-part-video", Icon::Video),
];

pub fn part_mark(kind: &str) -> Icon {
    PARTS
        .iter()
        .find(|p| p.0 == kind)
        .map_or(Icon::Text, |p| p.2)
}

/// "Video, 0:48" or "Picture".
pub fn kind_line(lang: Lang, s: &Shot) -> String {
    match (s.is_video(), s.seconds) {
        (true, Some(n)) => say(lang, "ach-video-long", [("length", length(n))]),
        (true, None) => t(lang, "ach-a-video", None),
        _ => t(lang, "ach-picture", None),
    }
}

pub fn focus(root: NodeRef<html::Div>, what: &'static str, after: u64) {
    set_timeout(
        move || {
            if let Some(el) = root
                .try_get_untracked()
                .flatten()
                .and_then(|r| r.query_selector(what).ok().flatten())
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = el.focus();
            }
        },
        std::time::Duration::from_millis(after),
    );
}

#[component]
pub fn AchievementFormPage(
    form: AchievementForm,
    phone: bool,
    shots: Shots,
    today: Day,
    #[prop(into)] catalogue: Signal<Catalogue>,
    #[prop(into)] offline: Signal<bool>,
    acts: FormActs,
    /// A drawn state, on the debug pages: "parts".
    #[prop(optional_no_strip)]
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<html::Div>::new();
    let no_event = Signal::derive(move || {
        (form.tried.get() && form.event.with(|n| n.trim().is_empty()))
            .then(|| t(ui.lang.get(), "ach-no-event", None))
    });
    let no_link = Signal::derive(move || {
        form.repository.with(|l| {
            let l = l.trim();
            (!l.is_empty() && !whole_link(l).starts_with("http"))
                .then(|| t(ui.lang.get(), "rt-link-wrong", None))
        })
    });
    let save = move |publish: bool| {
        form.tried.set(true);
        form.note.set(None);
        if untrack(|| no_event.get().is_some() || no_link.get().is_some()) {
            focus(root, "[aria-invalid=\"true\"]", 30);
            return;
        }
        acts.save.run(publish);
    };
    let title = move || {
        let called = form.called.get();
        if called.is_empty() {
            t(ui.lang.get(), "ach-new", None)
        } else {
            called
        }
    };
    let stuck = Signal::derive(move || {
        offline.get() || form.is_sending() || form.saving.with(Option::is_some)
    });
    let buttons = move || {
        view! {
            <span class="ach-buttons">
                {move || (!form.public.get()).then(|| view! {
                    <Button label=tr("ach-save-draft") kind=ButtonKind::Quiet disabled=stuck on_click=Callback::new(move |()| save(false)) />
                })}
                <Button label=Signal::derive(move || t(ui.lang.get(), if form.public.get() { "profile-save" } else { "ach-publish" }, None))
                    busy=Signal::derive(move || form.saving.with(Option::is_some)) disabled=stuck on_click=Callback::new(move |()| save(true)) />
            </span>
        }
    };

    // What the line under the head says.
    let wrong = move |m: String| {
        view! {
            <p class="form-message form-message-error t-label-regular" role="alert"><IconView icon=Icon::Alert size=18 /><span>{m}</span></p>
        }
        .into_any()
    };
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
        if let Some(s) = form.poster_going.get() {
            let words = [
                ("name", s.name),
                ("sent", mb(s.sent)),
                ("of", size_text(lang, s.of, true)),
            ];
            return Some(view! { <p class="ach-asked t-label-regular" role="status"><IconView icon=Icon::Upload size=18 /><span>{say(lang, "ach-poster-going", words)}</span></p> }.into_any());
        }
        let good = |k: &'static str| {
            view! { <p class="form-message form-message-success t-label-regular" role="status"><IconView icon=Icon::Check size=18 /><span>{t(lang, k, None)}</span></p> }.into_any()
        };
        match form.note.get()? {
            Note::Published => Some(good("ach-published")),
            Note::Saved => Some(good("ach-saved")),
            Note::NotPublished(c) => {
                failure(lang, "ach-not-published", Some(c)).map(IntoAny::into_any)
            }
            Note::NotSaved(c) => failure(lang, "prj-not-saved", Some(c)).map(IntoAny::into_any),
            Note::Wrong(m) => Some(wrong(m)),
        }
    };

    // The result ------------------------------------------------------------------
    let day_open = RwSignal::new(false);
    let (ends, day_focus, none) = (
        RwSignal::new(String::new()),
        RwSignal::new("date"),
        RwSignal::new(String::new()),
    );
    let day_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        form.day.with(|d| Day::parse(d)).map_or_else(
            || t(lang, "ach-choose-day", None),
            |d| d.format_with_weekday(lang),
        )
    });
    let result = view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-result") />
            <TextField label=tr("ach-event") value=form.event error=no_event autocomplete="off" />
            <div class="ach-side-by-side">
                <PickBox label=tr("ach-date") shown=day_shown on_click=Callback::new(move |()| day_open.set(true)) />
                <TextField label=tr("ach-place") value=form.result autocomplete="off" />
            </div>
            <TextField label=tr("ach-where") value=form.location autocomplete="off" />
            <TextArea label=tr("ach-strong") value=form.strong />
            <TextArea label=tr("ach-about") value=form.about />
            <ResultParts form=form />
            <AddPart form=form phone=phone root=root start=start />
        </section>
        <DateTimeSheet open=day_open day=form.day starts=none ends=ends marked=Signal::stored(Vec::new()) focus=day_focus day_only=true />
    };

    // The project and its files ------------------------------------------------------
    let project = view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-project-files") />
            <TextField label=tr("ach-project-name") value=form.project autocomplete="off" />
            <TextField label=tr("ach-github") value=form.repository error=no_link inputmode="url" autocomplete="off" />
            <AttachFiles form=form.files can_edit=true attach=Some(acts.attach) button="ach-add-files" asked=form.files_asked />
        </section>
    };

    let who = Signal::derive(move || form.audience.rule.with(|r| seen_by(ui.lang.get(), r)));
    let open_who = Callback::new(move |_| {
        form.who_was.set_value(form.audience.rule.get_untracked());
        form.who_open.set(true);
    });
    let sees = view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-who-sees") />
            <PickBox label=tr("ach-audience") shown=who on_click=open_who />
        </section>
    };
    let delete = move || {
        form.there.get().then(|| view! {
            <div class="ach-delete"><Button label=tr("ach-delete") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| form.delete_open.set(true)) /></div>
        })
    };
    let fields = view! {
        <div class="ach-fields" node_ref=root>
            {result}
            <LayoutPart form=form shots=shots acts=acts />
            <MediaPart form=form shots=shots phone=phone acts=acts />
            <Team form=form />
            {project}
            {sees}
            {delete}
        </div>
    };

    // Drawn once: while who sees it stands over the fields, they wait behind it.
    let page = move || {
        if phone {
            return view! {
                <nav class="cb-nav cb-nav-phone ach-bar">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                    {buttons}
                </nav>
                <h1 class="t-large-title" dir="auto">{title}</h1>
                {message}
                {fields}
            }
            .into_any();
        }
        view! {
            <header class="ach-editor-head">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                <h1 class="t-title" dir="auto">{title}</h1>
                {buttons}
            </header>
            {message}
            {fields}
        }
        .into_any()
    };

    // Who sees it is a step of the form: its own Save keeps it for the form's.
    let audience = move || {
        let pane = AudiencePane {
            on_save: Callback::new(move |()| {
                if form
                    .audience
                    .rule
                    .with_untracked(|r| unfinished(r).is_none())
                {
                    form.who_open.set(false);
                }
            }),
            saving: Signal::stored(false),
            can_edit: true,
            only_see: Some(OnlySee::Anyone),
        };
        let back = Callback::new(move |()| {
            form.audience.rule.set(form.who_was.get_value());
            form.who_open.set(false);
        });
        let a = form.audience;
        view! {
            <div class="cp-who" class:cp-who-phone=phone>
                <AudienceEditor name=form.event rule=a.rule subjects=a.subjects catalogue=catalogue count=a.count
                    failed=a.failed phone=phone on_back=back pane=pane />
            </div>
        }
    };
    let preview = (!phone).then(|| view! { <Preview form=form shots=shots /> });
    let sure = Signal::derive(move || {
        say(
            ui.lang.get(),
            "ach-delete-sure",
            [("name", form.called.get())],
        )
    });
    view! {
        <div class="ach-editor" class:ach-editor-pc=!phone>
            <div class="ach-writing" hidden=move || form.who_open.get()>{page()}</div>
            <div hidden=move || form.who_open.get() class="ach-preview-side">{preview}</div>
            <Show when=move || form.who_open.get()>{audience}</Show>
            <Sheet open=form.delete_open title=sure body=tr("ach-delete-what") confirm_dialog=true actions=Box::new(move || view! {
                <Button label=tr("ach-delete-yes") kind=ButtonKind::Destructive on_click=Callback::new(move |()| { form.delete_open.set(false); acts.delete.run(()); }) />
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.delete_open.set(false)) />
            }.into_any()) />
            <MediaChooser form=form shots=shots phone=phone acts=acts />
            <ShotSheet form=form shots=shots />
            <AskMedia form=form today=today offline=offline on_ask=acts.ask />
        </div>
    }
}

/// "github.com/wameedh" as an address; what isn't one stays as typed, and isn't saved.
fn whole_link(typed: &str) -> String {
    crate::controls::rich_dom::link_for(typed)
        .filter(|l| l.starts_with("http"))
        .unwrap_or_else(|| typed.to_string())
}

/// "18", of "31 MB".
fn mb(n: u64) -> String {
    format!("{:.0}", n as f64 / 1e6)
}

/// The parts added to the result: a text, or a name with its value (268:88982).
#[component]
pub fn ResultParts(form: AchievementForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let one = move |(key, p): (u32, Piece)| {
        let off = move || {
            view! {
                <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.parts.update(|v| v.retain(|x| x.0 != key))) />
            }
        };
        match p {
            Piece::Fact { label, value } => view! {
                <div class="ach-fact-row" data-part=key>
                    <TextField label=tr("ach-fact-name") value=label autocomplete="off" />
                    <TextArea label=tr("ach-fact-value") value=value />
                    {off()}
                </div>
            }
            .into_any(),
            Piece::Text { title, body } => view! {
                <div class="ach-text-part" data-part=key>
                    <div class="ach-text-title">
                        <TextField label=tr("ach-text-title") value=title autocomplete="off" />
                        {off()}
                    </div>
                    <RichText label=tr("ach-part-text") value=body disabled=Signal::derive(move || form.saving.with(Option::is_some)) files=None />
                </div>
            }
            .into_any(),
        }
    };
    view! { <For each=move || form.parts.get() key=|p| p.0 children=one /> }
}

#[component]
fn AddPart(
    form: AchievementForm,
    phone: bool,
    root: NodeRef<html::Div>,
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(start == Some("parts"));
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        PARTS
            .iter()
            .map(|(k, w, _)| (k.to_string(), t(lang, w, None)))
            .collect::<Vec<_>>()
    });
    let pick = Callback::new(move |kind: String| {
        let add = |p: Part| {
            if let Some(p) = form.piece(p) {
                form.parts.update(|v| v.push(p));
                focus(
                    root,
                    "[data-part]:last-of-type input, .ach-fact-row:last-of-type input",
                    60,
                );
            }
        };
        match kind.as_str() {
            "text" => add(Part::Text {
                title: t(ui.lang.get_untracked(), "ach-story", None),
                body: Vec::new(),
            }),
            "fact" => add(Part::Fact {
                label: String::new(),
                value: String::new(),
            }),
            "link" => form.files_asked.set(Some(true)),
            "file" => form.files_asked.set(Some(false)),
            "person" => focus(root, ".ach-find input", 60),
            _ => form.choose(Spot::Moment),
        }
    });
    view! {
        <div class="ach-add-part">
            <span class="menu-anchor">
                <Button label=tr("ach-add-part") kind=ButtonKind::Secondary on_click=Callback::new(move |()| open.update(|o| *o = !*o)) />
                <ChoiceMenu title=tr("ach-add-part") options=options value=RwSignal::new(String::new()) open=open phone=phone on_pick=pick lead=part_mark />
            </span>
            <p class="t-caption pj-quiet">{tr("ach-only-event")}</p>
        </div>
    }
}

/// The cover and the title, or the media team's own artwork (188:33544).
#[component]
fn LayoutPart(form: AchievementForm, shots: Shots, acts: FormActs) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<html::Input>::new();
    let over = RwSignal::new(false);
    let take = move |f: web_sys::File| {
        let lang = ui.lang.get_untracked();
        form.note.set(None);
        let (name, size) = (f.name(), f.size() as u64);
        if !POSTER_KINDS.contains(&f.type_().as_str()) {
            return form.note.set(Some(Note::Wrong(say(
                lang,
                "ach-poster-kind",
                [("name", name)],
            ))));
        }
        if size > POSTER_LIMIT {
            let words = [
                ("name", name),
                ("size", size_text(lang, size, true)),
                ("limit", size_text(lang, POSTER_LIMIT, true)),
            ];
            return form
                .note
                .set(Some(Note::Wrong(say(lang, "ach-poster-big", words))));
        }
        acts.send_poster.run(f);
    };
    let ask = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let option = move |custom: bool, key: &'static str| {
        view! {
            <button type="button" role="radio" class="aud-option t-label" class:aud-option-on=move || form.custom.get() == custom
                aria-checked=move || (form.custom.get() == custom).to_string() on:click=move |_| form.custom.set(custom)>{tr(key)}</button>
        }
    };
    let row = move |key: String, title: Signal<String>, under: Option<String>, buttons: AnyView| {
        view! {
            <div class="ach-cover-row">
                <span class="ach-cover-small"><Shown key=key of=shots.small /></span>
                <span class="row-text">
                    <span class="t-body-strong" dir="auto">{title}</span>
                    {under.map(|u| view! { <span class="t-caption pj-quiet" dir="auto">{u}</span> })}
                </span>
                {buttons}
            </div>
        }
    };
    let what = move || {
        let lang = ui.lang.get();
        if !form.custom.get() {
            let first = form.covers.with(|v| v.first().map(|r| r.of.clone()));
            let change = Callback::new(move |()| {
                form.choose(if form.covers.with_untracked(Vec::is_empty) {
                    Spot::Cover
                } else {
                    Spot::First
                });
            });
            return match first {
                Some(s) => {
                    let under = s
                        .album
                        .clone()
                        .map(|a| say(lang, "ach-from-album", [("album", a)]));
                    row(
                        s.key(),
                        tr("ach-cover-photo"),
                        under,
                        view! { <Button label=tr("ach-change") kind=ButtonKind::Secondary on_click=change /> }.into_any(),
                    )
                    .into_any()
                }
                None => view! {
                    <div class="ach-cover-row ach-cover-none">
                        <span class="row-text">
                            <span class="t-body-strong">{tr("ach-cover-photo")}</span>
                            <span class="t-caption pj-quiet">{tr("ach-cover-pick")}</span>
                        </span>
                        <Button label=tr("ach-choose") kind=ButtonKind::Secondary on_click=change />
                    </div>
                }
                .into_any(),
            };
        }
        match form.poster.get() {
            Some(p) => {
                let size = size_words(lang, p.size as f64);
                let buttons = view! {
                    <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.poster.set(None)) />
                    <Button label=tr("ach-change") kind=ButtonKind::Secondary disabled=Signal::derive(move || form.poster_going.with(Option::is_some)) on_click=ask />
                };
                row(
                    file_key(&p.file),
                    Signal::stored(p.name),
                    Some(size),
                    buttons.into_any(),
                )
                .into_any()
            }
            None => view! {
                <div class="ach-drop" class:sf-drop-over=move || over.get()
                    on:dragover=move |ev: web_sys::DragEvent| { ev.prevent_default(); over.set(true); }
                    on:dragleave=move |_| over.set(false)
                    on:drop=move |ev: web_sys::DragEvent| {
                        ev.prevent_default();
                        over.set(false);
                        if let Some(f) = ev.data_transfer().and_then(|d| d.files()).and_then(|l| l.get(0)) { take(f); }
                    }>
                    <IconView icon=Icon::Upload />
                    <p class="t-body-strong">{tr("ach-poster-up")}</p>
                    <p class="t-caption pj-quiet">{tr("ach-poster-what")}</p>
                    <Button label=tr("ach-choose-file") kind=ButtonKind::Secondary disabled=Signal::derive(move || form.poster_going.with(Option::is_some)) on_click=ask />
                </div>
            }
            .into_any(),
        }
    };
    view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-layout") />
            <div class="ach-options" role="radiogroup" aria-label=tr("ach-layout")>
                {option(false, "ach-standard")}{option(true, "ach-custom")}
            </div>
            {what}
            <input type="file" hidden accept="image/png,image/jpeg,application/pdf" node_ref=input
                on:change=move |_| if let Some(f) = chosen(input).into_iter().next() { take(f) } />
        </section>
    }
}

/// Its covers and its moments (268:87980), and asking the Media team for some (268:88650).
#[component]
fn MediaPart(form: AchievementForm, shots: Shots, phone: bool, acts: FormActs) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let inputs = [
        (Spot::Cover, NodeRef::<html::Input>::new()),
        (Spot::Moment, NodeRef::<html::Input>::new()),
    ];
    let send = move |at: Spot, all: Vec<web_sys::File>| {
        form.note.set(None);
        let room = untrack(|| form.room(at));
        for f in all.into_iter().take(room) {
            let lang = ui.lang.get_untracked();
            let (name, size, kind) = (f.name(), f.size() as u64, f.type_());
            if !kind.starts_with("image/") && !kind.starts_with("video/") {
                form.note.set(Some(Note::Wrong(say(
                    lang,
                    "ach-shot-kind",
                    [("name", name)],
                ))));
                continue;
            }
            if let Some(limit) = form.files.limits.get_untracked().of(&kind, false)
                && size > limit
            {
                form.note
                    .set(Some(Note::Wrong(too_big(lang, &name, size, limit))));
                continue;
            }
            acts.send.run((at, f));
        }
    };
    let buttons = move |(at, input): (Spot, NodeRef<html::Input>), key: &'static str| {
        let full = Signal::derive(move || form.room(at) == 0);
        view! {
            <div class="ach-choose">
                <Button label=tr(key) kind=ButtonKind::Secondary disabled=full on_click=Callback::new(move |()| form.choose(at)) />
                <Button label=tr("ach-upload") kind=ButtonKind::Quiet disabled=full on_click=Callback::new(move |()| if let Some(i) = input.get_untracked() { i.click() }) />
                <input type="file" hidden multiple accept="image/*,video/*" node_ref=input on:change=move |_| send(at, chosen(input)) />
            </div>
        }
    };
    let state = move |key: u32, list: RwSignal<Vec<ShotRow>>| {
        Memo::new(move |_| list.with(|v| v.iter().find(|r| r.key == key).cloned()))
    };
    let picture = move |row: Memo<Option<ShotRow>>, key: u32| {
        view! {
            <button type="button" class="ach-tile" disabled=move || row.with(|r| r.as_ref().is_some_and(|r| r.going != Going::There))
                aria-label=move || row.with(|r| r.as_ref().map(|r| r.of.caption.clone().unwrap_or_else(|| kind_line(ui.lang.get(), &r.of))))
                on:click=move |_| form.shot.set(Some(key))>
                {move || row.get().map(|r| match r.going {
                    Going::Sending(n) => view! { <span class="ach-going t-caption">{sending(ui.lang.get(), n)}</span> }.into_any(),
                    _ => view! {
                        <Shown key=r.of.key() of=shots.small />
                        {(r.of.is_video() && !phone).then(|| r.of.seconds.map(|n| view! { <span class="md-length">{length(n)}</span> }))}
                    }.into_any(),
                })}
            </button>
        }
    };
    let move_cover = move |key: u32, by: i32| {
        form.covers.update(|v| {
            if let Some(at) = v.iter().position(|r| r.key == key) {
                let to = at as i32 + by;
                if (0..v.len() as i32).contains(&to) {
                    v.swap(at, to as usize);
                }
            }
        });
    };
    let wall = NodeRef::<html::Div>::new();
    let cover = move |key: u32| {
        let row = state(key, form.covers);
        let along = move || {
            if ui.lang.get_untracked() == Lang::Ar {
                -1
            } else {
                1
            }
        };
        view! {
            <div class="ach-cover-tile" data-cover=key>
                {picture(row, key)}
                <div class="ach-cover-under">
                    // Its handle: the arrow keys move it, and it is dragged over the ones beside it.
                    <button type="button" class="ach-grip" aria-label=tr("ach-move-cover")
                        on:keydown=move |ev| {
                            let by = match ev.key().as_str() { "ArrowRight" => along(), "ArrowLeft" => -along(), _ => return };
                            ev.prevent_default();
                            move_cover(key, by);
                            if let Some(b) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()) {
                                set_timeout(move || { let _ = b.focus(); }, std::time::Duration::from_millis(30));
                            }
                        }
                        on:pointerdown=move |ev| {
                            ev.prevent_default();
                            if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                let _ = el.set_pointer_capture(ev.pointer_id());
                            }
                        }
                        on:pointermove=move |ev| if ev.buttons() & 1 == 1 {
                            let x = f64::from(ev.client_x()) * f64::from(along());
                            let Some(all) = wall.get_untracked().and_then(|r| r.query_selector_all("[data-cover]").ok()) else { return };
                            let middles: Vec<f64> = (0..all.length())
                                .filter_map(|i| all.get(i)?.dyn_into::<web_sys::Element>().ok())
                                .map(|e| e.get_bounding_client_rect())
                                .map(|b| (b.left() + b.width() / 2.0) * f64::from(along()))
                                .collect();
                            let at = form.covers.with_untracked(|v| v.iter().position(|r| r.key == key)).unwrap_or(0);
                            if at > 0 && middles.get(at - 1).is_some_and(|m| x < *m) {
                                move_cover(key, -1);
                            } else if middles.get(at + 1).is_some_and(|m| x > *m) {
                                move_cover(key, 1);
                            }
                        }>
                        <IconView icon=Icon::Drag size=16 />
                    </button>
                    <span class="t-caption">{move || row.with(|r| r.as_ref().map(|r| kind_line(ui.lang.get(), &r.of)))}</span>
                </div>
            </div>
        }
    };
    let moments_head = move || {
        let n = form.moments.with(Vec::len);
        let lang = ui.lang.get();
        if n == 0 {
            t(lang, "ach-moments", None)
        } else {
            say(lang, "ach-moments-n", [("n", n.to_string())])
        }
    };
    let asking = move || {
        let lang = ui.lang.get();
        match form.asked.get() {
            Some(a) => {
                let words = say(lang, "ach-asked-form", [("day", said_day(lang, &a.on))]);
                view! { <p class="ach-asked t-label-regular" role="status"><IconView icon=Icon::Alert size=18 /><span>{words}</span></p> }.into_any()
            }
            None => view! {
                <div class="ach-ask-row">
                    {(!phone).then(|| view! { <span class="t-body pj-quiet">{tr("ach-not-ready")}</span> })}
                    <Button label=tr("ach-ask-media") kind=ButtonKind::Quiet on_click=Callback::new(move |()| {
                        form.ask_failed.set(None);
                        form.tried.set(true);
                        // The ticket is named after the competition.
                        if form.event.with_untracked(|e| e.trim().is_empty()) {
                            if let Some(el) = document().query_selector(".ach-fields [aria-invalid=\"true\"]").ok().flatten()
                                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = el.focus(); }
                            return;
                        }
                        form.ask_open.set(true);
                    }) />
                </div>
            }
            .into_any(),
        }
    };
    let keys = |list: RwSignal<Vec<ShotRow>>| {
        move || list.with(|v| v.iter().map(|r| r.key).collect::<Vec<_>>())
    };
    view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-media") />
            <p class="t-caption pj-quiet">{tr("ach-covers-hint")}</p>
            <div class="ach-cover-wall" node_ref=wall><For each=keys(form.covers) key=|k| *k children=cover /></div>
            {buttons(inputs[0], "ach-choose-media")}
            <h3 class="t-body-strong ach-moments-head">{moments_head}</h3>
            <div class="ach-moment-wall">
                <For each=keys(form.moments) key=|k| *k children=move |k| picture(state(k, form.moments), k) />
            </div>
            {buttons(inputs[1], "ach-add-media")}
            {asking}
        </section>
    }
}

/// A picture of it: its caption, or out of the result. Media keeps its own.
#[component]
pub fn ShotSheet(form: AchievementForm, shots: Shots) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    let caption = RwSignal::new(String::new());
    let now = Memo::new(move |_| {
        let key = form.shot.get()?;
        let of = |l: RwSignal<Vec<ShotRow>>| {
            l.with(|v| v.iter().find(|r| r.key == key).map(|r| r.of.clone()))
        };
        of(form.covers).or_else(|| of(form.moments))
    });
    Effect::new(move |_| {
        if form.shot.get().is_some() {
            caption.set(
                now.get_untracked()
                    .and_then(|s| s.caption)
                    .unwrap_or_default(),
            );
            open.set(true);
        }
    });
    Effect::new(move |was: Option<bool>| {
        let on = open.get();
        if was == Some(true) && !on {
            form.shot.set(None);
        }
        on
    });
    let done = Callback::new(move |()| {
        if let Some(key) = form.shot.get_untracked() {
            let said = caption.with_untracked(|c| c.trim().chars().take(300).collect::<String>());
            form.say(key, |r| {
                r.of.caption = (!said.is_empty()).then(|| said.clone());
            });
        }
        open.set(false);
    });
    let off = Callback::new(move |()| {
        if let Some(key) = form.shot.get_untracked() {
            form.take_out(key);
        }
        open.set(false);
    });
    let title = Signal::derive(move || {
        now.with(|s| s.as_ref().map(|s| kind_line(ui.lang.get(), s)))
            .unwrap_or_default()
    });
    view! {
        <Sheet open=open title=title form=true actions=Box::new(move || view! {
            <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=off />
            <Button label=tr("ach-done") on_click=done />
        }.into_any())>
            {move || now.get().map(|s| view! { <span class="ach-sheet-picture"><Shown key=s.key() of=shots.small /></span> })}
            <TextField label=tr("ach-caption") value=caption autocomplete="off" />
        </Sheet>
    }
}

/// Media's albums and what is in them (268:88542): one press picks, another puts it back.
#[component]
pub fn MediaChooser(
    form: AchievementForm,
    shots: Shots,
    phone: bool,
    acts: FormActs,
) -> impl IntoView {
    const MORE: usize = 60;
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let album = RwSignal::new(String::new());
    let everything = RwSignal::new(false);
    let picked = RwSignal::new(Vec::<String>::new());
    let shown = RwSignal::new(MORE);
    Effect::new(move |_| {
        if form.choose_open.get() {
            picked.set(Vec::new());
            shown.set(MORE);
            acts.choices.run(());
        }
    });
    Effect::new(move |_| {
        album.track();
        everything.track();
        shown.set(MORE);
    });
    // The competition's own album first: its name is the event's.
    Effect::new(move |_| {
        form.choices.with(|c| {
            if let Load::Ready(c) = c
                && !c
                    .albums
                    .iter()
                    .any(|a| album.with_untracked(|x| *x == a.id))
            {
                let event = form.event.get_untracked().trim().to_lowercase();
                let first = c
                    .albums
                    .iter()
                    .find(|a| a.name.to_lowercase() == event)
                    .or(c.albums.first());
                album.set(first.map(|a| a.id.clone()).unwrap_or_default());
            }
        });
    });
    let rated = |r: &Option<String>| matches!(r.as_deref(), Some("A" | "B"));
    let there = Memo::new(move |_| {
        let (of, all) = (album.get(), everything.get());
        form.choices.with(|c| match c {
            Load::Ready(c) => c
                .items
                .iter()
                .filter(|i| i.album.as_ref() == Some(&of) && (all || rated(&i.rating)))
                .cloned()
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    });
    let room = Memo::new(move |_| form.choosing.get().map_or(0, |at| form.room(at)));
    let pick = move |id: &String| {
        picked.update(|v| {
            if let Some(at) = v.iter().position(|x| x == id) {
                v.remove(at);
            } else if room.get_untracked() == 1 {
                *v = vec![id.clone()];
            } else if v.len() < room.get_untracked() {
                v.push(id.clone());
            }
        });
    };
    let add = Callback::new(move |()| {
        let Some(at) = form.choosing.get_untracked() else {
            return;
        };
        let chosen = form.choices.with_untracked(|c| match c {
            Load::Ready(c) => picked
                .get_untracked()
                .iter()
                .filter_map(|id| {
                    let i = c.items.iter().find(|i| i.id == *id)?;
                    let of = i.album.as_ref();
                    Some(Shot {
                        item: Some(i.id.clone()),
                        kind: i.kind.clone(),
                        seconds: i.seconds,
                        by: i.by.clone(),
                        album: c
                            .albums
                            .iter()
                            .find(|a| Some(&a.id) == of)
                            .map(|a| a.name.clone()),
                        ..Shot::default()
                    })
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        });
        for s in chosen {
            let has = form
                .shots_of(at)
                .with_untracked(|v| v.iter().any(|r| r.of.item == s.item));
            if !has {
                form.put(at, s, Going::There);
            }
        }
        form.choose_open.set(false);
    });
    let count = move |id: &str| {
        form.choices.with(|c| match c {
            Load::Ready(c) => c
                .items
                .iter()
                .filter(|i| i.album.as_deref() == Some(id))
                .count(),
            _ => 0,
        })
    };
    let albums = move || {
        let all = form.choices.with(|c| match c {
            Load::Ready(c) => c.albums.clone(),
            _ => Vec::new(),
        });
        if phone {
            let options: Vec<SelectOption> = all
                .into_iter()
                .map(|a| SelectOption {
                    value: a.id,
                    label: a.name,
                })
                .collect();
            return view! { <Select label=tr("ach-album") options=Signal::stored(options) value=album /> }.into_any();
        }
        let rows = all
            .into_iter()
            .map(|a| {
                let (id, to) = (a.id.clone(), a.id.clone());
                let n = count(&a.id).to_string();
                let on = Signal::derive(move || album.with(|x| *x == id));
                view! { <ListRow title=a.name caption=n selected=on end=RowEnd::Chevron on_click=Callback::new(move |()| album.set(to.clone())) /> }
            })
            .collect_view();
        view! { <div class="ach-albums"><ListCard>{rows}</ListCard></div> }.into_any()
    };
    let wall = move || {
        let tile = move |i: wameedh_supa::media::Tile| {
            let (id, press) = (i.id.clone(), i.id.clone());
            let on = Memo::new(move |_| picked.with(|v| v.contains(&id)));
            let s = Shot {
                kind: i.kind.clone(),
                seconds: i.seconds,
                ..Shot::default()
            };
            view! {
                <button type="button" class="ach-pick" class:ach-picked=move || on.get() aria-pressed=move || on.get().to_string()
                    aria-label=move || kind_line(ui.lang.get(), &s) on:click=move |_| pick(&press)>
                    <crate::screens::media::MediaTile tile=i thumbs=shots.small />
                    {move || on.get().then(|| view! { <span class="ach-check"><IconView icon=Icon::Check size=16 /></span> })}
                </button>
            }
        };
        view! {
            <div class="ach-pick-wall">
                <For each=move || there.with(|v| v.iter().take(shown.get()).cloned().collect::<Vec<_>>()) key=|i| i.id.clone() children=tile />
                {move || (shown.get() < there.with(Vec::len)).then(|| {
                    let more = Callback::new(move |()| { shown.try_update(|n| *n += MORE); });
                    view! { <crate::screens::media::NearEnd on_near=more /> }
                })}
            </div>
        }
    };
    let what = Memo::new(move |_| {
        form.choices.with(|c| match c {
            Load::Loading => Load::Loading,
            Load::Error(c) => Load::Error(c.clone()),
            Load::Ready(c) => Load::Ready(c.albums.is_empty()),
        })
    });
    let body = move || {
        let lang = ui.lang.get();
        match what.get() {
            Load::Loading => view! {
                <div class="ach-pick-wall" aria-busy="true">{(0..9).map(|_| view! { <span class="sk ach-pick"></span> }).collect_view()}</div>
            }
            .into_any(),
            Load::Error(code) => load_error(lang, "fm-not-loaded", code, acts.choices),
            Load::Ready(true) => view! { <p class="t-body pj-quiet">{t(lang, "fm-none", None)}</p> }.into_any(),
            Load::Ready(false) => view! {
                <div class="ach-chooser">{albums}<div class="ach-chooser-wall">
                    {wall}
                    {move || there.with(Vec::is_empty).then(|| view! { <p class="t-body pj-quiet">{tr("ach-none-rated")}</p> })}
                </div></div>
                <div class="ach-filter">
                    <p class="t-caption pj-quiet">{tr("ach-rated-hint")}</p>
                    <Button label=Signal::derive(move || t(ui.lang.get(), if everything.get() { "ach-only-rated" } else { "ach-show-all" }, None))
                        kind=ButtonKind::Quiet on_click=Callback::new(move |()| everything.update(|e| *e = !*e)) />
                </div>
            }
            .into_any(),
        }
    };
    let add_label = Signal::derive(move || {
        let n = picked.with(Vec::len);
        match n {
            0 => t(ui.lang.get(), "ach-add", None),
            n => say(ui.lang.get(), "ach-add-n", [("n", n.to_string())]),
        }
    });
    view! {
        <Sheet open=form.choose_open title=tr("ach-choose-media") form=true actions=Box::new(move || view! {
            <span class="ach-chooser-end"></span>
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.choose_open.set(false)) />
            <Button label=add_label disabled=Signal::derive(move || picked.with(Vec::is_empty)) on_click=add />
        }.into_any())>
            <Show when=move || form.choose_open.get()>{body}</Show>
        </Sheet>
    }
}

/// A ticket to the Media team (268:88650).
#[component]
fn AskMedia(
    form: AchievementForm,
    today: Day,
    #[prop(into)] offline: Signal<bool>,
    on_ask: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let day_open = RwSignal::new(false);
    let (starts, ends, focus) = (
        RwSignal::new(String::new()),
        RwSignal::new(String::new()),
        RwSignal::new("date"),
    );
    let shown = Signal::derive(move || {
        form.day_said(ui.lang.get(), form.ask_day, today)
            .unwrap_or_else(|| t(ui.lang.get(), "ach-no-day", None))
    });
    view! {
        <Sheet open=form.ask_open title=tr("ach-ask-media") form=true actions=Box::new(move || view! {
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=form.ask_busy on_click=Callback::new(move |()| form.ask_open.set(false)) />
            <Button label=tr("ach-ask") busy=form.ask_busy disabled=offline on_click=on_ask />
        }.into_any())>
            <TextArea label=tr("ach-need") value=form.ask_what />
            <PickBox label=tr("ach-by") shown=shown on_click=Callback::new(move |()| day_open.set(true)) />
            <p class="t-caption pj-quiet">{tr("ach-ask-hint")}</p>
            {move || failure(ui.lang.get(), "ach-not-asked", form.ask_failed.get())}
        </Sheet>
        <DateTimeSheet open=day_open day=form.ask_day starts=starts ends=ends marked=Signal::stored(Vec::new()) focus=focus day_only=true />
    }
}

/// The team: an account, or a name typed as it is for somebody of another university.
#[component]
fn Team(form: AchievementForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = RwSignal::new(false);
    let part = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(n) = form.mate.get() {
            part.set(
                form.team
                    .with_untracked(|v| v.get(n).and_then(|m| m.part.clone()))
                    .unwrap_or_default(),
            );
            open.set(true);
        }
    });
    Effect::new(move |was: Option<bool>| {
        let on = open.get();
        if was == Some(true) && !on {
            form.mate.set(None);
        }
        on
    });
    let who = Signal::derive(move || {
        form.mate
            .get()
            .and_then(|n| form.team.with(|v| v.get(n).map(|m| m.name.clone())))
            .unwrap_or_default()
    });
    let done = Callback::new(move |()| {
        if let Some(n) = form.mate.get_untracked() {
            let said = part.with_untracked(|c| c.trim().chars().take(120).collect::<String>());
            form.team.update(|v| {
                if let Some(m) = v.get_mut(n) {
                    m.part = (!said.is_empty()).then_some(said);
                }
            });
        }
        open.set(false);
    });
    let off = Callback::new(move |()| {
        if let Some(n) = form.mate.get_untracked() {
            form.team.update(|v| {
                if n < v.len() {
                    v.remove(n);
                }
            });
        }
        open.set(false);
    });
    let rows = move || {
        let all = form.team.get();
        (!all.is_empty()).then(|| {
            let rows = all
                .into_iter()
                .enumerate()
                .map(|(n, m)| view! {
                    <ListRow title=m.name end=RowEnd::Value(Signal::stored(m.part.unwrap_or_default())) on_click=Callback::new(move |()| form.mate.set(Some(n))) />
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        })
    };
    let found = move || {
        let lang = ui.lang.get();
        let typed = form.finder.words.with(|w| w.trim().to_string());
        if typed.chars().count() < 2 {
            return None;
        }
        let people = form
            .finder
            .found
            .get()
            .into_iter()
            .map(|p| {
                let under = found_under(lang, &p).unwrap_or_default();
                let m = Mate {
                    id: Some(p.id),
                    name: p.name.clone(),
                    part: None,
                };
                view! { <ListRow title=p.name caption=under end=RowEnd::Nothing on_click=Callback::new(move |()| form.join(m.clone())) /> }
            })
            .collect_view();
        let m = Mate {
            name: typed.chars().take(120).collect(),
            ..Mate::default()
        };
        let as_typed = say(lang, "ach-add-name", [("name", m.name.clone())]);
        Some(view! {
            <ListCard>{people}
                <ListRow title=as_typed caption=tr("ach-add-name-who") end=RowEnd::Nothing on_click=Callback::new(move |()| form.join(m.clone())) />
            </ListCard>
        })
    };
    view! {
        <section class="ach-section">
            <SectionHeader title=tr("ach-team") />
            {rows}
            <div class="ach-find"><TextField label=tr("ach-add-person") value=form.finder.words helper=tr("ach-person-hint") autocomplete="off" /></div>
            {found}
            <Sheet open=open title=who form=true actions=Box::new(move || view! {
                <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=off />
                <Button label=tr("ach-done") on_click=done />
            }.into_any())>
                <TextField label=tr("ach-did") value=part autocomplete="off" />
            </Sheet>
        </section>
    }
}

/// PC: the head of its page, as it changes.
#[component]
fn Preview(form: AchievementForm, shots: Shots) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let face = Memo::new(move |_| {
        if form.custom.get()
            && let Some(p) = form.poster.get()
        {
            return Some((file_key(&p.file), true));
        }
        form.covers.with(|v| {
            v.iter()
                .find(|r| r.going == Going::There)
                .map(|r| (r.of.key(), false))
        })
    });
    let words = move || {
        let lang = ui.lang.get();
        if face.with(|f| f.as_ref().is_some_and(|f| f.1)) {
            return None;
        }
        let text = |s: RwSignal<String>| s.with(|v| v.trim().to_string());
        let (event, result, place) = (text(form.event), text(form.result), text(form.location));
        let day = form.day.get();
        let of = |event: &str| full_line(lang, event, Some(&day), Some(&place));
        let (line, big) = if result.is_empty() {
            (of(""), event)
        } else {
            (of(&event), result)
        };
        Some(view! {
            {(!line.is_empty()).then(|| view! { <p class="t-label ach-line" dir="auto">{line}</p> })}
            {(!big.is_empty()).then(|| view! { <p class="t-display ach-place" dir="auto">{big}</p> })}
            <p class="t-body ach-strong" dir="auto">{text(form.strong)}</p>
        })
    };
    view! {
        <aside class="ach-preview" aria-label=move || t(ui.lang.get(), "ach-as-seen", None)>
            <p class="t-label-regular pj-quiet">{move || t(ui.lang.get(), "ach-as-seen", None)}</p>
            {move || face.get().map(|(key, poster)| view! {
                <span class="ach-preview-cover" class:ach-preview-poster=poster><Shown key=key of=shots.large /></span>
            })}
            {words}
        </aside>
    }
}

impl AchievementForm {
    /// "Sat 12 Dec", with its year when it isn't this one.
    fn day_said(&self, lang: Lang, day: RwSignal<String>, today: Day) -> Option<String> {
        let d = day.with(|d| Day::parse(d))?;
        Some(if d.year == today.year {
            d.short_with_weekday(lang)
        } else {
            d.format_with_weekday(lang)
        })
    }
}
