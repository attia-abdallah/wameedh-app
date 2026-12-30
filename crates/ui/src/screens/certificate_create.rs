//! P4.10 Create a certificate (Figma 124:20863 PC, 122:31822 phone): one made by hand, for a
//! workshop or for something that is none of ours. A page: on a PC with the certificate beside
//! the form (Figma 124:20863), on a phone behind Preview.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::certificates::Layout;
use wameedh_supa::given::{AllCertificates, MadeByHand, NewMember, NewPage};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, Select, SelectOption,
    Sheet, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::applications::message;
use crate::screens::certificate_design::Desk;
use crate::screens::certificate_design::said;
use crate::screens::certificate_forms::{AddForm, WhoseFields};
use crate::screens::certificate_paper::saying;
use crate::screens::certificate_sheet::{CertificateSheet, Look, Words, month_words};
use crate::screens::session_files::{AttachFiles, ContentForm};

pub const TEAM: &str = "team";
const ONE: &str = "one";

#[derive(Clone, Copy)]
pub struct CreateForm {
    /// Who, the reason and the text, as in Add someone.
    pub add: AddForm,
    /// ONE or TEAM.
    pub kind: RwSignal<String>,
    pub team: RwSignal<String>,
    pub members: RwSignal<Vec<NewMember>>,
    /// The sheet that adds one.
    pub member: AddForm,
    /// What its check page shows: a text, then files and links.
    pub text: RwSignal<String>,
    pub files: ContentForm,
    /// Empty: for no event.
    pub workshop: RwSignal<String>,
    /// Empty: the standard one.
    pub design: RwSignal<String>,
    pub previewing: RwSignal<bool>,
    /// What the preview is drawn with: the design's page, its pictures and the fonts.
    pub desk: Desk,
}

impl CreateForm {
    pub fn new() -> Self {
        Self {
            add: AddForm::new(),
            kind: RwSignal::new(ONE.into()),
            team: RwSignal::new(String::new()),
            members: RwSignal::new(Vec::new()),
            member: AddForm::new(),
            text: RwSignal::new(String::new()),
            files: ContentForm::new(),
            workshop: RwSignal::new(String::new()),
            design: RwSignal::new(String::new()),
            previewing: RwSignal::new(false),
            desk: Desk::new(),
        }
    }

    pub fn clear(&self) {
        self.add.clear();
        self.kind.set(ONE.into());
        self.team.set(String::new());
        self.members.set(Vec::new());
        self.member.clear();
        self.text.set(String::new());
        self.files.fill(None, None);
        self.workshop.set(String::new());
        self.design.set(String::new());
        self.previewing.set(false);
    }

    pub fn show(&self) {
        self.clear();
        self.add.open.set(true);
    }

    pub fn for_team(&self) -> bool {
        self.kind.with(|k| k == TEAM)
    }

    /// The name on it.
    pub fn whose(&self) -> String {
        if self.for_team() {
            self.team.with(|n| n.trim().to_string())
        } else {
            self.add.whose()
        }
    }

    fn check_page(&self) -> Option<NewPage> {
        let page = NewPage {
            text: self.text.with(|t| t.trim().to_string()),
            files: self.files.attached(),
        };
        (page != NewPage::default()).then_some(page)
    }

    fn page(&self, all: &AllCertificates) -> Layout {
        self.design.with(|id| {
            all.designs
                .iter()
                .find(|d| d.id == *id)
                .map_or_else(Layout::standard, |d| d.layout.clone())
        })
    }

    /// What is sent; none while something is missing.
    fn filled(&self, all: &AllCertificates) -> Option<MadeByHand> {
        let given = |s: RwSignal<String>| Some(s.get()).filter(|s| !s.is_empty());
        let (workshop, design) = (given(self.workshop), given(self.design));
        let own = all
            .workshops
            .iter()
            .any(|w| Some(&w.id) == workshop.as_ref() && w.design.is_some());
        let layout = (own && design.is_none()).then(Layout::standard);
        let page = self.check_page();
        if !self.for_team() {
            return Some(MadeByHand {
                layout,
                page,
                ..self.add.by_hand(workshop, design)?
            });
        }
        let full =
            |s: RwSignal<String>| Some(s.with(|s| s.trim().to_string())).filter(|s| !s.is_empty());
        Some(MadeByHand {
            workshop,
            design,
            name: full(self.team)?,
            reason: full(self.add.reason)?,
            line: full(self.add.line)?,
            members: Some(self.members.get()).filter(|m| !m.is_empty())?,
            layout,
            page,
            ..MadeByHand::default()
        })
    }
}

#[component]
pub fn CreateCertificate(
    form: CreateForm,
    all: Signal<AllCertificates>,
    on_create: Callback<MadeByHand>,
    #[prop(into)] offline: Signal<bool>,
    /// To a design of one's own, for whoever may upload them; the form waits.
    on_upload: Callback<()>,
    #[prop(into)] can_upload: Signal<bool>,
    /// Sends a file for its check page: its row, and the file.
    on_file: Callback<(u32, web_sys::File)>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let add = form.add;
    add.follow();
    // A workshop with a design of its own: its certificates are on it.
    Effect::new(move |was: Option<String>| {
        let now = form.workshop.get();
        if was.is_some_and(|w| w != now) {
            let own = all.with_untracked(|a| {
                a.workshops
                    .iter()
                    .find(|w| w.id == now)
                    .and_then(|w| w.design.clone())
            });
            form.design.set(own.unwrap_or_default());
        }
        now
    });
    let workshops = Signal::derive(move || {
        let none = SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "ca-no-event", None),
        };
        let rows = all.with(|a| {
            a.workshops
                .iter()
                .map(|w| SelectOption {
                    value: w.id.clone(),
                    label: w.name.clone(),
                })
                .collect::<Vec<_>>()
        });
        std::iter::once(none).chain(rows).collect::<Vec<_>>()
    });
    let designs = Signal::derive(move || {
        let standard = SelectOption {
            value: String::new(),
            label: format!("{}\nWameedh", t(ui.lang.get(), "cd-standard", None)),
        };
        let rows = all.with(|a| {
            a.designs
                .iter()
                .map(|d| {
                    let by = d.by.clone().map(|by| {
                        let mut a = FluentArgs::new();
                        a.set("by", by);
                        format!("\n{}", t(ui.lang.get(), "ce-by", Some(&a)))
                    });
                    SelectOption {
                        value: d.id.clone(),
                        label: format!("{}{}", d.name, by.unwrap_or_default()),
                    }
                })
                .collect::<Vec<_>>()
        });
        std::iter::once(standard).chain(rows).collect::<Vec<_>>()
    });
    // The box itself holds one line: the name, without who uploaded it.
    let design = Signal::derive(move || {
        let id = form.design.get();
        let label = designs.get().into_iter().find(|d| d.value == id)?.label;
        label.lines().next().map(String::from)
    });
    let empty = move |field: RwSignal<String>, key: &'static str| {
        Signal::derive(move || {
            (add.pressed.get() && field.with(|f| f.trim().is_empty()))
                .then(|| t(ui.lang.get(), key, None))
        })
    };
    let failed = move || {
        let mut a = FluentArgs::new();
        a.set("code", add.failed.get()?);
        Some(message(
            "form-message-error",
            Icon::Alert,
            t(ui.lang.get(), "ca-not-created", Some(&a)),
        ))
    };
    let create = Callback::new(move |()| {
        if add.busy.get_untracked() || form.files.is_sending() {
            return;
        }
        add.pressed.set(true);
        add.failed.set(None);
        match untrack(|| all.with(|a| form.filled(a))) {
            Some(new) => on_create.run(new),
            // What is missing is said beside its field.
            None => form.previewing.set(false),
        }
    });

    let layout = Signal::derive(move || {
        let page = all.with(|a| form.page(a));
        let line = add.line.with(|l| l.trim().to_string());
        // Nothing written yet: nothing there, rather than the design's own words half filled.
        saying(&page, &line)
    });
    let look = Signal::derive(move || Look {
        page: form
            .design
            .with(|d| !d.is_empty())
            .then(|| form.desk.page.get().unwrap_or_default()),
        fonts: all.with(|a| a.fonts.clone()),
        images: form.desk.images.get(),
    });
    let words = Signal::derive(move || {
        let id = form.workshop.get();
        let line = add.line.with(|l| l.trim().to_string());
        all.with(|a| {
            let w = a.workshops.iter().find(|w| w.id == id);
            let month = w.and_then(|w| w.month.clone()).unwrap_or_else(|| {
                let now = js_sys::Date::new_0();
                format!("{}-{:02}", now.get_full_year(), now.get_month() + 1)
            });
            Words {
                name: form.whose(),
                workshop: w.map_or(line, |w| w.name.clone()),
                // Its number comes once it is made.
                code: format!("W-{}-0000", month.get(..4).unwrap_or_default()),
                month: month_words(&month),
                president: a.president.clone().unwrap_or_default(),
                ..Words::default()
            }
        })
    });
    let label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", form.whose());
        t(ui.lang.get(), "cd-picture", Some(&a))
    });
    let preview = move || {
        view! {
            <div class="ca-preview">
                <CertificateSheet layout=layout look=look words=words fonts_ready=form.desk.fonts_ready label=label />
                {move || form.for_team().then(|| view! { <p class="ckp-preview t-label-regular">{tr("ca-team-shows")}</p> })}
            </div>
        }
    };
    let reason = move || {
        view! {
            <TextArea label=tr("cc-reason") value=add.reason error=empty(add.reason, "cc-needs-reason") />
            <TextArea label=tr("cc-line") value=add.line error=empty(add.line, "ca-needs-line")
                helper=if phone { Signal::stored(String::new()) } else { tr("cc-line-help") } />
        }
    };
    let kinds = Signal::derive(move || {
        [(ONE, "ca-one-person"), (TEAM, "ca-a-team")]
            .map(|(v, k)| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let nobody = Signal::derive(move || {
        (add.pressed.get() && form.members.with(Vec::is_empty))
            .then(|| t(ui.lang.get(), "ca-needs-member", None))
    });
    let members = move || {
        let lang = ui.lang.get();
        let all = form.members.get();
        (!all.is_empty()).then(|| {
            let rows = all
                .into_iter()
                .enumerate()
                .map(|(i, m)| {
                    let name = [("name", m.name.clone())];
                    let title = if m.person.is_some() {
                        m.name.clone()
                    } else {
                        said(lang, "ca-no-account", &name)
                    };
                    view! {
                        <div class="row ws-file">
                            <span class="row-text">
                                <span class="row-title t-body" dir="auto">{title}</span>
                                {m.student_id.clone().map(|n| view! { <span class="row-caption t-label-regular">{n}</span> })}
                            </span>
                            <IconButton icon=Icon::Close label=said(lang, "sf-take-off", &name) disabled=add.busy
                                on_click=Callback::new(move |_| form.members.update(|v| { v.remove(i); })) />
                        </div>
                    }
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        })
    };
    let team = move || {
        view! {
            <TextField label=tr("ca-team-name") value=form.team error=empty(form.team, "ca-needs-team") autocomplete="off" />
            <h2 class="t-headline ckp-part">{tr("ca-members")}</h2>
            {members}
            {move || nobody.get().map(|w| message("form-message-error", Icon::Alert, w))}
            <div class="ca-add">
                <Button label=tr("ca-add-member") kind=ButtonKind::Quiet
                    disabled=Signal::derive(move || add.busy.get() || form.members.with(|m| m.len() >= 30))
                    on_click=Callback::new(move |()| form.member.show()) />
            </div>
        }
    };
    let put_in = Callback::new(move |()| {
        form.member.pressed.set(true);
        let Some(m) = untrack(|| form.member.member()) else {
            return;
        };
        form.members.update(|v| {
            // The same account isn't in it twice.
            if m.person.is_none() || v.iter().all(|x| x.person != m.person) {
                v.push(m);
            }
        });
        form.member.clear();
    });
    let member_sheet = move || {
        view! {
            <Sheet open=form.member.open title=tr("ca-add-member") form=true wide=true
                actions=Box::new(move || view! {
                    <div class="close-actions">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.member.open.set(false)) />
                        <Button label=tr("apl-add-yes") on_click=put_in />
                    </div>
                }.into_any())>
                <div class="wp apl-add"><WhoseFields form=form.member member=true /></div>
            </Sheet>
        }
    };
    let of = move || {
        view! {
            <Select label=tr("ca-from-label") options=workshops value=form.workshop search=tr("ca-search") />
        }
    };
    let fields = move || {
        view! {
            {failed}
            <div class="cd-no-label"><ChoiceGroup label=tr("ca-whose") options=kinds value=form.kind /></div>
            {move || if form.for_team() {
                team().into_any()
            } else {
                view! { <div class="ca-whose"><WhoseFields form=add /></div> }.into_any()
            }}
            {(!phone).then(of)}
            {reason()}
            {phone.then(of)}
            <div class="ca-design">
                <Select label=tr("ca-design") options=designs value=form.design shown=design />
                {move || can_upload.get().then(|| view! {
                    <Button label=tr("cs-upload") kind=ButtonKind::Secondary disabled=offline on_click=on_upload />
                })}
            </div>
            <h2 class="t-headline ckp-part">{tr("ckp-title")}</h2>
            <TextArea label=tr("ckp-text") value=form.text />
            <AttachFiles form=form.files can_edit=true attach=Some(on_file) />
        }
    };
    // The form stays under the preview, as it was.
    let body = move || {
        view! {
            <div class="wp apl-add ca-form" hidden=form.previewing>{fields()}</div>
            {move || form.previewing.get().then(preview)}
        }
    };
    let look_button = move || {
        let label = Signal::derive(move || {
            let key = if form.previewing.get() {
                "ca-back-to-form"
            } else {
                "ca-preview"
            };
            t(ui.lang.get(), key, None)
        });
        view! {
            <Button label=label kind=ButtonKind::Secondary disabled=add.busy
                on_click=Callback::new(move |()| form.previewing.update(|p| *p = !*p)) />
        }
    };
    let create_button = move || {
        view! { <Button label=tr("ca-create-yes") busy=add.busy
        disabled=Signal::derive(move || offline.get() || form.files.is_sending()) on_click=create /> }
    };
    if phone {
        return view! {
            <div class="ct apl ct-phone cc">
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| {
                        if form.previewing.get_untracked() {
                            form.previewing.set(false);
                        } else {
                            add.open.set(false);
                        }
                    }) />
                </div>
                <div class="ct-page">
                    <h1 class="t-large-title">{tr("ca-create")}</h1>
                    {body()}
                    <div class="ct-form-bar apl-bar">{look_button()}{create_button()}</div>
                </div>
                {member_sheet()}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="ct apl cc ca-create pc-main">
            <section class="ca-create-form">
                <div class="cs-head">
                    <h1 class="t-large-title">{tr("ca-create")}</h1>
                    <div class="ca-acts">
                        <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| add.open.set(false)) />
                        {create_button()}
                    </div>
                </div>
                <div class="wp apl-add ca-form">{fields()}</div>
            </section>
            <section class="ca-create-preview" aria-label=tr("ca-preview")>
                <p class="t-label">{tr("ca-preview")}</p>
                {preview()}
            </section>
            {member_sheet()}
        </div>
    }
    .into_any()
}
