//! Making a project and changing one (P6.06, 235:82025, a new one 235:82096): only its name is
//! asked for (R78). Who sees it and who can ask to join is the workshops' audience editor.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::audience::AudienceRule;
use wameedh_supa::people::Catalogue;
use wameedh_supa::projects::{Draft, Page};
use wameedh_supa::text::Block;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichText, RowEnd, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::audience::{AudienceEditor, AudiencePane, unfinished};
use crate::screens::logistics_words::new_id;
use crate::screens::no_posts::Finder;
use crate::screens::projects::MentorSheet;
use crate::screens::sessions::PickBox;
use crate::screens::ticket::failure;
use crate::screens::workshop_editor::AudienceForm;
use crate::shared::own_field::{OwnFields, OwnFieldsEditor};

#[derive(Clone, Copy)]
pub struct ProjectForm {
    pub open: RwSignal<bool>,
    /// The one being changed is read again before it opens.
    pub reading: RwSignal<bool>,
    new: RwSignal<bool>,
    /// A new one's is made here: asked twice, it is made once.
    id: RwSignal<String>,
    pub name: RwSignal<String>,
    /// What it was called when this opened.
    called: RwSignal<String>,
    pub objective: RwSignal<Vec<Block>>,
    pub looking: RwSignal<String>,
    pub places: RwSignal<String>,
    pub mentor: RwSignal<Option<(String, String)>>,
    pub audience: AudienceForm,
    pub shown: RwSignal<bool>,
    pub show_team: RwSignal<bool>,
    pub own: OwnFields,
    pub mentor_open: RwSignal<bool>,
    pub finder: Finder,
    pub picked: RwSignal<Option<(String, String)>>,
    /// Who sees it stands over the form, with what it was.
    pub who_open: RwSignal<bool>,
    who_was: StoredValue<AudienceRule>,
    pub tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    was: RwSignal<Option<Draft>>,
}

/// Members see a new one, and ask to join.
fn members() -> AudienceRule {
    let mut r = AudienceRule::default();
    r.see.mode = "members".into();
    r.apply.mode = "same".into();
    r
}

impl ProjectForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            reading: RwSignal::new(false),
            new: RwSignal::new(true),
            id: RwSignal::new(String::new()),
            name: RwSignal::new(String::new()),
            called: RwSignal::new(String::new()),
            objective: RwSignal::new(Vec::new()),
            looking: RwSignal::new(String::new()),
            places: RwSignal::new(String::new()),
            mentor: RwSignal::new(None),
            audience: AudienceForm::new(),
            shown: RwSignal::new(true),
            show_team: RwSignal::new(true),
            own: OwnFields::new(),
            mentor_open: RwSignal::new(false),
            finder: Finder::new(),
            picked: RwSignal::new(None),
            who_open: RwSignal::new(false),
            who_was: StoredValue::new(AudienceRule::default()),
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            was: RwSignal::new(None),
        }
    }

    fn fill(&self, p: &Page, new: bool) {
        self.new.set(new);
        self.id.set(if new { new_id() } else { p.row.id.clone() });
        self.name.set(p.row.name.clone());
        self.called.set(p.row.name.clone());
        self.objective.set(p.objective.clone());
        self.looking.set(p.row.looking.clone().unwrap_or_default());
        self.places
            .set(p.row.places.map(|n| n.to_string()).unwrap_or_default());
        self.mentor.set(
            p.row
                .mentor
                .as_ref()
                .map(|m| (m.id.clone(), m.name.clone())),
        );
        self.audience
            .rule
            .set(p.audience.clone().unwrap_or_else(members));
        self.audience.count.set(None);
        self.audience.failed.set(None);
        self.shown.set(p.row.hidden_on.is_none());
        self.show_team.set(new || p.row.show_team);
        self.own.fill(&p.parts);
        for s in [
            self.mentor_open,
            self.who_open,
            self.tried,
            self.saving,
            self.reading,
        ] {
            s.set(false);
        }
        self.failed.set(None);
        self.was.set(Some(untrack(|| self.written())));
        self.open.set(true);
    }

    /// A new one; what was half written comes back.
    pub fn add(&self) {
        if self.new.get_untracked() && self.was.with_untracked(Option::is_some) {
            self.open.set(true);
        } else {
            self.fill(&Page::default(), true);
        }
    }

    pub fn edit(&self, p: &Page) {
        self.fill(p, false);
    }

    /// Nothing written stays.
    pub fn end(&self) {
        for s in [
            self.open,
            self.reading,
            self.saving,
            self.who_open,
            self.mentor_open,
        ] {
            s.set(false);
        }
        self.was.set(None);
    }

    pub fn changed(&self) -> bool {
        self.was
            .with(|w| w.as_ref().is_some_and(|w| *w != self.written()))
    }

    pub fn is_new(&self) -> bool {
        self.new.get()
    }

    pub fn written(&self) -> Draft {
        Draft {
            id: self.id.get(),
            name: self.name.get().trim().into(),
            objective: self.objective.get(),
            looking: self.looking.get().trim().into(),
            places: self.places.get().parse().ok().filter(|n| *n > 0),
            mentor: self.mentor.get().map(|m| m.0),
            audience: self.audience.rule.get(),
            shown: self.shown.get(),
            show_team: self.show_team.get(),
            parts: self.own.parts(),
        }
    }
}

impl Default for ProjectForm {
    fn default() -> Self {
        Self::new()
    }
}

/// "Members", or what the audience was set to.
pub(crate) fn seen_by(lang: Lang, r: &AudienceRule) -> String {
    let key = match r.see.mode.as_str() {
        "anyone" => "aud-anyone",
        "accounts" => "aud-accounts",
        "members" => "aud-members",
        _ => "aud-conditions",
    };
    t(lang, key, None)
}

#[component]
pub fn ProjectFormPage(
    form: ProjectForm,
    phone: bool,
    #[prop(into)] catalogue: Signal<Catalogue>,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<leptos::html::Div>::new();
    let no_name = Signal::derive(move || {
        (form.tried.get() && form.name.with(|n| n.trim().is_empty()))
            .then(|| t(ui.lang.get(), "prj-no-name", None))
    });
    // Whole numbers only, in Western digits.
    Effect::new(move |_| {
        let clean: String = form.places.with(|v| {
            v.chars()
                .filter_map(|c| match c {
                    '0'..='9' => Some(c),
                    '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
                    _ => None,
                })
                .take(3)
                .collect()
        });
        if form.places.with_untracked(|v| *v != clean) {
            form.places.set(clean);
        }
    });
    let save = Callback::new(move |()| {
        form.tried.set(true);
        if form.name.with_untracked(|n| n.trim().is_empty()) {
            request_animation_frame(move || {
                use wasm_bindgen::JsCast;
                if let Some(el) = root
                    .try_get_untracked()
                    .flatten()
                    .and_then(|r| r.query_selector("[aria-invalid=\"true\"]").ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            });
            return;
        }
        on_save.run(());
    });
    let title = move || {
        let called = form.called.get();
        if form.is_new() || called.is_empty() {
            t(ui.lang.get(), "prj-new", None)
        } else {
            called
        }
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
        failure(lang, "prj-not-saved", form.failed.get()).map(IntoAny::into_any)
    };
    let mentor = Signal::derive(move || {
        form.mentor
            .get()
            .map_or_else(|| t(ui.lang.get(), "prj-choose", None), |m| m.1)
    });
    let who = Signal::derive(move || form.audience.rule.with(|r| seen_by(ui.lang.get(), r)));
    let open_who = Callback::new(move |_| {
        form.who_was.set_value(form.audience.rule.get_untracked());
        form.who_open.set(true);
    });
    let open_mentor = Callback::new(move |_| {
        form.finder.words.set(String::new());
        form.picked.set(None);
        form.mentor_open.set(true);
    });
    let mentor_done = Callback::new(move |()| {
        form.mentor.set(form.picked.get_untracked());
        form.mentor_open.set(false);
    });
    let button = move || {
        view! { <Button label=tr("profile-save") busy=form.saving disabled=offline on_click=save /> }
    };
    let fields = move || {
        view! {
            <div class="pj-fields" node_ref=root>
                {message}
                <TextField label=tr("prj-name") value=form.name error=no_name autocomplete="off" />
                <RichText label=tr("prj-objective") value=form.objective disabled=form.saving files=None />
                <TextField label=tr("prj-who-for") value=form.looking autocomplete="off" />
                <TextField label=tr("prj-places") value=form.places inputmode="numeric" autocomplete="off" />
                <div class="pj-mentor">
                    <PickBox label=tr("prj-mentor") shown=mentor on_click=open_mentor />
                    {move || form.mentor.with(Option::is_some).then(|| view! {
                        <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.mentor.set(None)) />
                    })}
                </div>
                <PickBox label=tr("prj-who-sees") shown=who on_click=open_who />
                <ListCard>
                    <ListRow title=tr("prj-shown") end=RowEnd::Switch(form.shown) />
                    <ListRow title=tr("prj-show-team") end=RowEnd::Switch(form.show_team) />
                </ListCard>
                <OwnFieldsEditor of=form.own />
            </div>
        }
    };
    // Its audience is a step of the form: its own Save keeps it for the form's.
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
            only_see: None,
        };
        let back = Callback::new(move |()| {
            form.audience.rule.set(form.who_was.get_value());
            form.who_open.set(false);
        });
        let a = form.audience;
        view! {
            <div class="cp-who" class:cp-who-phone=phone>
                <AudienceEditor name=form.name rule=a.rule subjects=a.subjects catalogue=catalogue count=a.count
                    failed=a.failed phone=phone on_back=back pane=pane />
            </div>
        }
    };
    let page = move || {
        if phone {
            return view! {
                <div class="auth-nav give-nav ct-nav pj-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                    {button}
                </div>
                <div class="pj-page">
                    <h1 class="t-large-title" dir="auto">{title}</h1>
                    {fields}
                </div>
            }
            .into_any();
        }
        view! {
            <div class="pj-page">
                <h1 class="t-large-title" dir="auto">{title}</h1>
                {fields}
                <div class="ct-form-end">
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=form.saving on_click=on_back />
                    {button}
                </div>
            </div>
        }
        .into_any()
    };
    view! {
        <Show when=move || form.who_open.get() fallback=page>{audience}</Show>
        <MentorSheet open=form.mentor_open finder=form.finder picked=form.picked name=form.name
            busy=false failed=None on_done=mentor_done />
    }
}
