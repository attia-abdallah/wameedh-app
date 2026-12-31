//! P4.03 Fit a name (Figma 107:2340, saved 144:27000, not saved 144:27403, phone 107:2728) and
//! P4.09 Edit one certificate (113:16798, 144:32132, phone 457:40624): one person's
//! certificate, changed alone. The page is P4.01's: the same zones, frames and pickers.

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::certificates::{Layout, Zone};
use wameedh_supa::given::{OneEditor, Standing};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ChoiceMenu, IconButton, Switch, TextArea, TextField};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::screens::applications::message;
use crate::screens::certificate_design::{
    AddBack, Align, ColourPick, Desk, FileInput, Frames, Picked, SizeAndColour, ZoneText, new_text,
    resize, said, size_pick,
};
use crate::screens::certificate_paper::{line_zone, saying, words_of};
use crate::screens::certificate_sheet::{CertificateSheet, Look, Words};
use crate::shared::load::{Load, load_error};

/// How it is, to know whether something changed.
#[derive(Debug, Clone, Default, PartialEq)]
struct Now {
    name: String,
    line: String,
    design: Option<String>,
    layout: Layout,
}

/// What is sent: a name, a line when it isn't the usual one, and the zones when they aren't.
#[derive(Debug, Clone, PartialEq)]
pub struct Saving {
    pub name: String,
    pub line: Option<String>,
    pub zones: Option<(Option<String>, Layout)>,
}

#[derive(Clone, Copy)]
pub struct One {
    /// The zones, the one picked, the pictures and the fonts.
    pub desk: Desk,
    pub state: RwSignal<Load<OneEditor>>,
    /// None: the standard one.
    pub design: RwSignal<Option<String>>,
    pub name: RwSignal<String>,
    pub line: RwSignal<String>,
    was: RwSignal<Now>,
    /// Saved, and whether its name changed.
    pub saved: RwSignal<Option<bool>>,
}

/// The page of a design; without one, the club's.
fn page_of(e: &OneEditor, design: Option<&str>) -> Layout {
    e.designs
        .iter()
        .find(|d| Some(d.id.as_str()) == design)
        .map_or_else(Layout::standard, |d| d.layout.clone())
}

/// What it says when nobody wrote anything else, on this page.
fn usual_line(e: &OneEditor, layout: &Layout) -> String {
    e.usual.line.clone().unwrap_or_else(|| {
        let words = words_of(&e.certificate.code, &e.certificate.now);
        // Its line was removed from this page: what the design says, still nobody's own words.
        let design = page_of(e, e.usual.design.as_deref());
        line_zone(layout)
            .or_else(|| line_zone(&design))
            .map_or_else(String::new, |z| words.fill(&z.text()))
    })
}

fn at_first(e: &OneEditor) -> Now {
    let now = &e.certificate.now;
    let layout = now.layout.clone().unwrap_or_else(Layout::standard);
    Now {
        name: now.name.clone(),
        line: now.line.clone().unwrap_or_else(|| usual_line(e, &layout)),
        design: now.design.clone(),
        layout,
    }
}

fn to_send(e: &OneEditor, now: &Now) -> Saving {
    let usual = usual_line(e, &now.layout);
    let line = now.line.trim();
    // One made by hand has no other words to go back to.
    let by_hand = e.certificate.now.role == "special";
    let line = match line.is_empty() || line == usual {
        true => by_hand.then_some(usual),
        false => Some(line.to_string()),
    };
    let follows =
        now.design == e.usual.design && now.layout == page_of(e, e.usual.design.as_deref());
    Saving {
        name: now.name.trim().to_string(),
        line,
        zones: (!follows).then(|| (now.design.clone(), now.layout.clone())),
    }
}

impl One {
    pub fn new() -> Self {
        Self {
            desk: Desk::new(),
            state: RwSignal::new(Load::Loading),
            design: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            line: RwSignal::new(String::new()),
            was: RwSignal::new(Now::default()),
            saved: RwSignal::new(None),
        }
    }

    pub fn editor(&self) -> Option<OneEditor> {
        self.state.with(|s| match s {
            Load::Ready(e) => Some(e.clone()),
            _ => None,
        })
    }

    pub fn show(&self, e: OneEditor) {
        let first = at_first(&e);
        self.put(&first);
        self.was.set(first);
        self.state.set(Load::Ready(e));
    }

    fn put(&self, n: &Now) {
        self.name.set(n.name.clone());
        self.line.set(n.line.clone());
        self.design.set(n.design.clone());
        self.desk.picked.set(
            n.layout
                .zones
                .iter()
                .find(|z| z.kind == "name")
                .map(|z| z.id.clone()),
        );
        self.desk.layout.set(n.layout.clone());
    }

    fn now(&self) -> Now {
        Now {
            name: self.name.with(|n| n.trim().to_string()),
            line: self.line.with(|l| l.trim().to_string()),
            design: self.design.get(),
            layout: self.desk.layout.get(),
        }
    }

    pub fn changed(&self) -> bool {
        self.was.with(|w| *w != self.now())
    }

    /// None while it can't be saved.
    pub fn sending(&self) -> Option<Saving> {
        let e = self.editor()?;
        Some(to_send(&e, &self.now())).filter(|s| !s.name.is_empty())
    }

    /// What was sent is what there is now; what was written meanwhile still waits.
    pub fn kept(&self, sent: &Saving) {
        let now = untrack(|| self.now());
        let same = untrack(|| self.sending()).as_ref() == Some(sent);
        let named = self.was.with_untracked(|w| w.name != sent.name);
        if same {
            self.was.set(now);
            self.saved.set(Some(named));
        }
    }

    /// Another page under it, for this certificate; words nobody wrote become that page's.
    pub fn use_design(&self, design: Option<String>) {
        let Some(e) = self.editor() else { return };
        let mut now = self.now();
        let usual = now.line == usual_line(&e, &now.layout);
        now.layout = page_of(&e, design.as_deref());
        now.design = design;
        if usual {
            now.line = usual_line(&e, &now.layout);
        }
        self.put(&now);
    }

    /// As its workshop's design has it. A name put right stays right.
    pub fn reset(&self) {
        let Some(e) = self.editor() else { return };
        let layout = page_of(&e, e.usual.design.as_deref());
        self.put(&Now {
            name: self.was.with(|w| w.name.clone()),
            line: usual_line(&e, &layout),
            design: e.usual.design.clone(),
            layout,
        });
    }

    fn is_usual(&self) -> bool {
        let Some(e) = self.editor() else { return true };
        let (now, name) = (self.now(), self.was.with(|w| w.name.clone()));
        let s = to_send(&e, &now);
        now.name == name
            && s.zones.is_none()
            && (s.line.is_none() || now.line == usual_line(&e, &now.layout))
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_save: Callback<()>,
    /// Another page: its picture is read.
    pub on_design: Callback<Option<String>>,
    pub on_reset: Callback<()>,
    pub on_image: Callback<web_sys::File>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

/// "Two lines" and "shrink", as two switches: with both off a long name would leave the page,
/// so turning one off turns the other on.
fn long_switches(desk: Desk, two: &'static str, shrink: &'static str) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let long = Memo::new(move |_| {
        desk.layout.with(|l| {
            l.zones
                .iter()
                .find(|z| z.kind == "name")
                .map(|z| z.long.clone())
                .unwrap_or_default()
        })
    });
    let one = move |key: &'static str, other: &'static str| {
        let label = Signal::derive(move || t(ui.lang.get(), key, None));
        let on = RwSignal::new(long.with_untracked(|l| l != other));
        Effect::new(move |_| {
            let now = long.with(|l| l != other);
            if on.get_untracked() != now {
                on.set(now);
            }
        });
        Effect::new(move |_| {
            let want = on.get();
            if want != long.with_untracked(|l| l != other) {
                let to = if want { "both" } else { other };
                desk.layout.update(|l| {
                    if let Some(z) = l.zones.iter_mut().find(|z| z.kind == "name") {
                        z.long = to.into();
                    }
                });
            }
        });
        view! {
            <div class="ce-switch">
                <span class="t-body">{label}</span>
                <Switch on=on label=label />
            </div>
        }
    };
    view! {
        {one(two, "shrink")}
        {one(shrink, "two")}
    }
}

#[component]
pub fn CertificateOne(
    one: One,
    acts: Acts,
    /// Fit the name (P4.03); else everything (P4.09).
    fit: bool,
    #[prop(into)] offline: Signal<bool>,
    /// Pictures go on the club's Drive: for whoever edits the designs.
    #[prop(into)]
    may_image: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let desk = one.desk;
    let picked_words = RwSignal::new(Picked::default());
    let lower = RwSignal::new(0.0_f64);
    let editor = Memo::new(move |_| one.editor().unwrap_or_default());
    let fonts = Signal::derive(move || editor.with(|e| e.fonts.clone()));
    let may_edit = Memo::new(move |_| editor.with(|e| e.may_edit));
    // Something else was changed: it isn't saved any more.
    Effect::new(move |_| {
        if one.changed() && one.saved.with_untracked(Option::is_some) {
            one.saved.set(None);
        }
    });
    let words = Signal::derive(move || {
        editor.with(|e| Words {
            name: one.name.get(),
            president: e.president.clone().unwrap_or_default(),
            ..words_of(&e.certificate.code, &e.certificate.now)
        })
    });
    // Its own words in the place of the design's.
    let shown = Signal::derive(move || {
        let layout = desk.layout.get();
        editor.with(|e| {
            let printed = words.with(|w| line_zone(&layout).map(|z| w.fill(&z.text())));
            let usual = usual_line(e, &layout);
            let line = one.line.with(|l| l.trim().to_string());
            let line = if line.is_empty() { usual } else { line };
            match printed {
                Some(p) if p != line => saying(&layout, &line),
                _ => layout,
            }
        })
    });
    let look = Signal::derive(move || Look {
        page: one
            .design
            .get()
            .map(|_| desk.page.get().unwrap_or_default()),
        fonts: fonts.get(),
        images: desk.images.get(),
    });
    let label =
        Signal::derive(move || said(ui.lang.get(), "cd-picture", &[("name", one.name.get())]));
    let paper = move || {
        // On a phone the name is fitted with the buttons under it, not with a finger over it.
        let frames = may_edit.get() && !(fit && phone);
        view! {
            <div class="cd-paper" class:ce-wide=!fit>
                {if frames {
                    // The bar styles the words of a text added here. The line has one look.
                    let bar = Signal::derive(move || {
                        !phone && desk.zone().is_some_and(|z| !desk.layout.with(|l| is_line(l, &z)))
                    });
                    let only = fit.then_some("name");
                    view! {
                        <CertificateSheet layout=shown look=look words=words fonts_ready=desk.fonts_ready label=label lower=lower>
                            {match only {
                                Some(only) => view! {
                                    <Frames desk=desk words=picked_words fonts=fonts quiet=true only=only lower=lower bar=bar />
                                }.into_any(),
                                None => view! {
                                    <Frames desk=desk words=picked_words fonts=fonts quiet=true lower=lower bar=bar />
                                }.into_any(),
                            }}
                        </CertificateSheet>
                    }.into_any()
                } else {
                    view! {
                        <CertificateSheet layout=shown look=look words=words fonts_ready=desk.fonts_ready label=label />
                    }.into_any()
                }}
            </div>
        }
    };

    let told = move || {
        let lang = ui.lang.get();
        let saved = one.saved.get().map(|name| {
            let given = editor.with(|e| e.certificate.state == Standing::Confirmed);
            let line = [
                Some(t(
                    lang,
                    if name { "ce-saved-name" } else { "ce-saved" },
                    None,
                )),
                given.then(|| t(lang, "ce-old-version", None)),
            ];
            let line = line.into_iter().flatten().collect::<Vec<_>>().sentences();
            message("form-message-success", Icon::Check, line)
        });
        let failed = desk.failed.get().map(|code| {
            message(
                "form-message-error",
                Icon::Alert,
                said(lang, "ce-not-saved", &[("code", code)]),
            )
        });
        view! { {saved}{failed} }
    };
    let no_name = Signal::derive(move || {
        one.name
            .with(|n| n.trim().is_empty())
            .then(|| t(ui.lang.get(), "cc-needs-name", None))
    });
    let save = move || {
        view! {
            <Button label=tr("cd-save") busy=desk.saving
                disabled=Signal::derive(move || offline.get() || !one.changed() || no_name.with(Option::is_some))
                on_click=acts.on_save />
        }
    };
    let reset = move || {
        view! {
            <Button label=tr("ce-reset") kind=ButtonKind::Quiet
                disabled=Signal::derive(move || desk.saving.get() || one.is_usual())
                on_click=acts.on_reset />
        }
    };
    let step = move |by: f64| {
        Callback::new(move |()| {
            desk.layout.update(|l| {
                if let Some(z) = l.zones.iter_mut().find(|z| z.kind == "name") {
                    let n = (z.size + by).clamp(8.0, 120.0);
                    // Shrinking starts under it.
                    z.smallest = z.smallest.min(n);
                    resize(z, n);
                }
            })
        })
    };

    let fit_fields = move || {
        view! {
            <TextField label=tr("ce-name-on") value=one.name error=no_name autocomplete="off" />
            {if phone {
                view! {
                    <div class="cd-ways">
                        <Button label=tr("ce-smaller") kind=ButtonKind::Secondary on_click=step(-2.0) />
                        <Button label=tr("ce-bigger") kind=ButtonKind::Secondary on_click=step(2.0) />
                    </div>
                }.into_any()
            } else {
                size_pick(desk).into_any()
            }}
            {long_switches(desk, "ce-two", "ce-shrink")}
        }
    };

    let image_input = NodeRef::<html::Input>::new();
    let design_open = RwSignal::new(false);
    let designs = Signal::derive(move || {
        let lang = ui.lang.get();
        let club = format!("{}\nWameedh", t(lang, "cd-standard", None));
        let rows = editor.with(|e| {
            e.designs
                .iter()
                .map(|d| {
                    let by =
                        d.by.clone()
                            .map(|by| format!("\n{}", said(lang, "ce-by", &[("by", by)])));
                    (
                        d.id.clone(),
                        format!("{}{}", d.name, by.unwrap_or_default()),
                    )
                })
                .collect::<Vec<_>>()
        });
        std::iter::once((String::new(), club))
            .chain(rows)
            .collect::<Vec<_>>()
    });
    let design_now = RwSignal::new(String::new());
    Effect::new(move |_| design_now.set(one.design.get().unwrap_or_default()));
    let kind = Memo::new(move |_| {
        desk.zone()
            .map(|z| {
                if desk.layout.with(|l| is_line(l, &z)) {
                    "line".to_string()
                } else {
                    z.kind
                }
            })
            .unwrap_or_default()
    });
    // Another zone: no words are picked in it.
    Effect::new(move |_| {
        desk.picked.track();
        picked_words.set(Picked::default());
    });
    // What the picked zone is made of.
    let part = move || {
        match kind.get().as_str() {
        "name" => view! {
            <SizeAndColour desk=desk phone=phone />
            {long_switches(desk, "ce-two-long", "ce-shrink-zone")}
        }
        .into_any(),
        "text" => view! {
            <ZoneText desk=desk words=picked_words />
            <SizeAndColour desk=desk phone=phone />
            <Align desk=desk />
        }
        .into_any(),
        "line" | "code" => view! { <SizeAndColour desk=desk phone=phone /> }.into_any(),
        "qr" | "mark" | "rule" => view! {
            <ColourPick desk=desk phone=phone standard=Signal::derive(move || one.design.with(Option::is_none)) />
        }
        .into_any(),
        _ => ().into_any(),
    }
    };
    let has_line = Memo::new(move |_| desk.layout.with(|l| line_zone(l).is_some()));
    let first_name = move || {
        one.name
            .with(|n| crate::shared::names::first_name(n).to_string())
    };
    let gone = Memo::new(move |_| desk.removable());
    let was =
        Signal::derive(move || editor.with(|e| one.design.with(|d| page_of(e, d.as_deref()))));
    let edit_fields = move || {
        let by_hand = editor.with(|e| e.certificate.now.role == "special");
        view! {
            <TextField label=tr("cd-field-name") value=one.name error=no_name autocomplete="off" />
            {move || has_line.get().then(|| view! {
                <TextArea label=tr(if by_hand { "cc-line" } else { "cd-workshop-line" }) value=one.line />
            })}
            {part}
            {move || gone.get().then(|| view! {
                <div class="cd-quiet">
                    <Button label=tr("cd-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| desk.remove()) />
                </div>
            })}
            <h2 class="t-headline cd-part" dir="auto">{move || said(ui.lang.get(), "ce-for", &[("name", first_name())])}</h2>
            <div class="ce-only">
                <span class="menu-anchor">
                    <Button label=tr("ce-another") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |()| design_open.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("ce-another") options=designs value=design_now open=design_open phone=phone
                        on_pick=Callback::new(move |id: String| {
                            let id = (!id.is_empty()).then_some(id);
                            if one.design.with_untracked(|d| *d != id) {
                                acts.on_design.run(id);
                            }
                        }) />
                </span>
                <Button label=tr("cd-add-text") kind=ButtonKind::Quiet on_click=Callback::new(move |()| {
                    desk.add(desk.layout.with_untracked(|l| new_text(ui.lang.get_untracked(), l)));
                }) />
                {move || may_image.get().then(|| view! {
                    <Button label=tr("cd-add-image") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| {
                        if let Some(i) = image_input.get_untracked() { i.click(); }
                    }) />
                })}
                <AddBack desk=desk was=was />
            </div>
            <p class="cd-hint t-caption">{tr("ce-drag")}</p>
            <FileInput node=image_input accept=".png,.jpg,.jpeg,.svg" on_file=acts.on_image />
        }
    };
    let fields = move || {
        if fit {
            fit_fields().into_any()
        } else {
            edit_fields().into_any()
        }
    };

    let title = move || {
        let lang = ui.lang.get();
        if fit {
            return t(lang, "ce-fit", None);
        }
        // The name as saved: it doesn't move while it is written.
        let name = one.was.with(|w| w.name.clone());
        if name.is_empty() {
            t(lang, "ce-edit", None)
        } else {
            said(lang, "ce-title", &[("name", name)])
        }
    };
    let sub = move || {
        let lang = ui.lang.get();
        let of = editor.with(|e| e.workshop.as_ref().map(|w| w.name.clone()));
        if fit {
            let name = one.was.with(|w| w.name.clone());
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            return [Some(name), of]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(sep);
        }
        [of, Some(t(lang, "ce-only", None))]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .sentences()
    };
    let stage = Memo::new(move |_| {
        one.state.with(|s| match s {
            Load::Loading => String::new(),
            Load::Error(c) => c.clone(),
            Load::Ready(_) => "ready".into(),
        })
    });
    let ready = Memo::new(move |_| stage.with(|s| s == "ready"));
    let page = move || {
        let _ = stage.get();
        one.state.with_untracked(|s| match s {
            Load::Loading => {
                view! { <div class="cd-paper cd-loading" class:ce-wide=!fit aria-busy="true"></div> }
                    .into_any()
            }
            Load::Error(code) => load_error(
                ui.lang.get_untracked(),
                "ce-error",
                code.clone(),
                acts.on_retry,
            ),
            Load::Ready(_) => view! { {paper} }.into_any(),
        })
    };
    let edits = Memo::new(move |_| ready.get() && may_edit.get());
    if phone {
        return view! {
            <div class="cd cd-phone ce">
                <div class="cd-main">
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back /></nav>
                    <div class="ce-head">
                        <h1 class="t-large-title" dir="auto">{title}</h1>
                        {move || edits.get().then(reset)}
                    </div>
                    {(!fit).then(|| view! { <p class="cd-of t-body" dir="auto">{sub}</p> })}
                    {told}
                    {page}
                    {move || edits.get().then(fields)}
                    {move || edits.get().then(|| view! { <div class="ct-form-bar">{save()}</div> })}
                </div>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="cd ce" class:ce-fit=fit>
            <div class="cd-main">
                <div class="cd-head ce-head-pc">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                    <h1 class="t-large-title" dir="auto">{title}</h1>
                    {move || (!fit && edits.get()).then(|| view! { <span class="ce-end">{reset()}{save()}</span> })}
                </div>
                <p class="cd-of t-body" dir="auto">{sub}</p>
                {page}
            </div>
            {move || edits.get().then(|| view! {
                <aside class="cd-panel ce-panel">
                    {told}
                    {fields()}
                    {fit.then(|| view! {
                        <p class="cd-hint t-caption">{tr("ce-drag-name")}</p>
                        <div class="cd-ways">{reset()}{save()}</div>
                    })}
                </aside>
            })}
        </div>
    }
    .into_any()
}

/// Whether this zone is the one that says what the person did.
fn is_line(l: &Layout, z: &Zone) -> bool {
    line_zone(l).is_some_and(|x| x.id == z.id)
}

/// `#one-*`.
#[cfg(debug_assertions)]
#[component]
pub fn Preview(state: String) -> impl IntoView {
    use wameedh_supa::certificates::{Design, ForWorkshop};
    use wameedh_supa::given::{OneCertificate, Shown};
    let fit = state.starts_with("fit");
    let kind = state
        .trim_start_matches("fit")
        .trim_start_matches("edit")
        .to_string();
    let mut page = Layout::first(true);
    // The two zones as Figma draws them for Sara (113:16798).
    if let Some(z) = page.zones.iter_mut().find(|z| z.kind == "name") {
        (z.y, z.h) = (214.0, 70.0);
        z.weight = 500;
    }
    if let Some(z) = page.zones.iter_mut().find(|z| z.id == "line") {
        z.y = 292.0;
    }
    page.zones.retain(|z| z.kind != "code");
    let design = |id: &str, name: &str, by: &str| Design {
        id: id.into(),
        name: name.into(),
        by: Some(by.into()),
        layout: page.clone(),
        ..Design::default()
    };
    let designs = vec![
        design("d", "Python for engineers", "Rania Saidi"),
        design("r", "Robotics contest 2027", "Rania Saidi"),
        design("a", "Achievement, dark", "Meriem Talbi"),
    ];
    let own = !fit && kind != "standard";
    let (name, about, month) = if fit {
        (
            "Abderrahmane Benmohamed-Bouzid",
            "Embedded Systems",
            "2026-12",
        )
    } else {
        ("Sara Meziane", "Python for engineers", "2026-11")
    };
    let e = OneEditor {
        may_edit: kind != "readonly",
        workshop: Some(ForWorkshop {
            id: "w".into(),
            name: about.into(),
            month: Some(month.into()),
            design: None,
        }),
        certificate: OneCertificate {
            id: "c".into(),
            code: "W-2026-0142".into(),
            state: if kind == "given" {
                Standing::Confirmed
            } else {
                Standing::ToConfirm
            },
            now: Shown {
                name: name.into(),
                about: about.into(),
                month: month.into(),
                role: "attendee".into(),
                design: own.then(|| "d".into()),
                layout: own.then(|| page.clone()),
                ..Shown::default()
            },
            ..OneCertificate::default()
        },
        usual: wameedh_supa::given::Usual {
            design: own.then(|| "d".into()),
            line: None,
        },
        designs,
        president: Some("Yacine Ouali".into()),
        ..OneEditor::default()
    };
    let one = One::new();
    one.desk
        .page
        .set(Some(crate::screens::certificate_design::sample_page()));
    match kind.as_str() {
        "loading" => {}
        "error" => one.state.set(Load::Error("D-503".into())),
        _ => one.show(e),
    }
    let shrink = |one: One| {
        one.desk.layout.update(|l| {
            if let Some(z) = l.zones.iter_mut().find(|z| z.kind == "name") {
                z.size = 40.0;
            }
        })
    };
    match kind.as_str() {
        "saving" => {
            shrink(one);
            one.desk.saving.set(true);
        }
        "saved" | "given" => one.saved.set(Some(true)),
        "notsaved" => {
            shrink(one);
            one.desk.failed.set(Some("D-500".into()));
        }
        "text" => {
            let z = one
                .desk
                .layout
                .with_untracked(|l| new_text(expect_context::<Ui>().lang.get_untracked(), l));
            one.desk.add(z);
        }
        "line" => one.desk.picked.set(Some("line".into())),
        "colour" => provide_context(crate::controls::PickerOpen),
        "removed" => {
            for id in ["line", "qr"] {
                one.desk.picked.set(Some(id.into()));
                one.desk.remove();
            }
        }
        "noname" => one.name.set(String::new()),
        _ => {}
    }
    let nothing = Callback::new(|()| ());
    let acts = Acts {
        on_save: nothing,
        on_design: Callback::new(move |d| one.use_design(d)),
        on_reset: Callback::new(move |()| one.reset()),
        on_image: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let offline = kind == "offline";
    super::door::sample::framed("workshop-management", move |phone| {
        view! {
            <CertificateOne one=one acts=acts fit=fit offline=Signal::stored(offline) may_image=Signal::stored(true) phone=phone />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::certificates::Design;
    use wameedh_supa::given::{OneCertificate, Shown, Usual};

    fn sara() -> OneEditor {
        OneEditor {
            certificate: OneCertificate {
                now: Shown {
                    name: "Sara Meziane".into(),
                    about: "Embedded Systems".into(),
                    month: "2026-12".into(),
                    role: "attendee".into(),
                    ..Shown::default()
                },
                ..OneCertificate::default()
            },
            designs: vec![Design {
                id: "d".into(),
                layout: Layout::first(false),
                ..Design::default()
            }],
            ..OneEditor::default()
        }
    }

    #[test]
    fn only_what_is_its_own_is_sent() {
        let e = sara();
        let mut now = at_first(&e);
        assert_eq!(now.line, "took part in Embedded Systems, December 2026");
        let same = Saving {
            name: "Sara Meziane".into(),
            line: None,
            zones: None,
        };
        assert_eq!(to_send(&e, &now), same);
        now.name = " Sarah Meziane ".into();
        now.line = "helped, May 2026".into();
        let s = to_send(&e, &now);
        assert_eq!(s.name, "Sarah Meziane");
        assert_eq!(s.line.as_deref(), Some("helped, May 2026"));
        assert_eq!(s.zones, None, "it still follows its workshop's design");
        now.line = String::new();
        assert_eq!(to_send(&e, &now).line, None, "no words: the design's");
        let mut bare = at_first(&e);
        bare.layout.zones.retain(|z| z.kind != "text");
        let s = to_send(&e, &bare);
        assert_eq!(s.line, None, "its line removed: nobody wrote another");
        assert!(s.zones.is_some());
        now.layout.zones[1].size = 40.0;
        assert_eq!(
            to_send(&e, &now).zones,
            Some((None, now.layout.clone())),
            "the standard page, changed for one person"
        );
        (now.design, now.layout) = (Some("d".into()), Layout::first(false));
        assert!(to_send(&e, &now).zones.is_some(), "another design");
    }

    #[test]
    fn one_made_by_hand_never_loses_its_words() {
        let mut e = sara();
        e.certificate.now.role = "special".into();
        e.certificate.now.line = Some("placed second".into());
        e.usual = Usual {
            design: None,
            line: Some("placed second".into()),
        };
        let mut now = at_first(&e);
        assert_eq!(to_send(&e, &now).line.as_deref(), Some("placed second"));
        now.line = "  ".into();
        assert_eq!(to_send(&e, &now).line.as_deref(), Some("placed second"));
    }
}
