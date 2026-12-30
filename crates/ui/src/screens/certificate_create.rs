//! P4.10 Create a certificate (Figma 124:20863 PC, 122:31822 phone): one made by hand, for a
//! workshop or for something that is none of ours. A page: on a PC with the certificate beside
//! the form (Figma 124:20863), on a phone behind Preview.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::certificates::Layout;
use wameedh_supa::given::{AllCertificates, MadeByHand};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Select, SelectOption, TextArea};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::applications::message;
use crate::screens::certificate_design::Desk;
use crate::screens::certificate_forms::{AddForm, WhoseFields};
use crate::screens::certificate_paper::saying;
use crate::screens::certificate_sheet::{CertificateSheet, Look, Words, month_words};

#[derive(Clone, Copy)]
pub struct CreateForm {
    /// Who, the reason and the text, as in Add someone.
    pub add: AddForm,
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
            workshop: RwSignal::new(String::new()),
            design: RwSignal::new(String::new()),
            previewing: RwSignal::new(false),
            desk: Desk::new(),
        }
    }

    pub fn clear(&self) {
        self.add.clear();
        self.workshop.set(String::new());
        self.design.set(String::new());
        self.previewing.set(false);
    }

    pub fn show(&self) {
        self.clear();
        self.add.open.set(true);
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
        Some(MadeByHand {
            layout: (own && design.is_none()).then(Layout::standard),
            ..self.add.by_hand(workshop, design)?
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
        if add.busy.get_untracked() {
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
                name: add.whose(),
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
        a.set("name", add.whose());
        t(ui.lang.get(), "cd-picture", Some(&a))
    });
    let preview = move || {
        view! {
            <div class="ca-preview">
                <CertificateSheet layout=layout look=look words=words fonts_ready=form.desk.fonts_ready label=label />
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
    let of = move || {
        view! {
            <Select label=tr("ca-from-label") options=workshops value=form.workshop search=tr("ca-search") />
        }
    };
    let fields = move || {
        view! {
            {failed}
            <div class="ca-whose"><WhoseFields form=add /></div>
            {(!phone).then(of)}
            {reason()}
            {phone.then(of)}
            <div class="ca-design">
                <Select label=tr("ca-design") options=designs value=form.design shown=design />
                {move || can_upload.get().then(|| view! {
                    <Button label=tr("cs-upload") kind=ButtonKind::Secondary disabled=offline on_click=on_upload />
                })}
            </div>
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
        view! { <Button label=tr("ca-create-yes") busy=add.busy disabled=offline on_click=create /> }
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
        </div>
    }
    .into_any()
}
