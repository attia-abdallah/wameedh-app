//! P0.44 Fonts (PC 73:14296 to 421:94236, phone 457:12431 to 457:22422; R18, R139): the
//! app admin picks one Latin and one Arabic font for each kind of text, from IBM Plex
//! (bundled, the default), the drawn wordmark (the club name only) or a font file they
//! uploaded, and applies them for everyone; Reset all goes back to IBM Plex. Picking a
//! font with "Use for all texts" ticked sets it for every kind of text of that script
//! but the club name. Nothing changes for anyone until Apply.
//!
//! Upload a font file (abdallah, 16 Dec; 724:159240 to 724:161058) first opens a dialog
//! (a sheet on a phone): the languages the font covers and the kinds of text it is for,
//! one or more of each. The font is then offered only in those choosers, never applied.

use std::collections::BTreeMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::fonts::{FontChoice, FontSettings, KINDS, default_font};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// The largest font file (the server checks it again).
pub const LIMIT: f64 = 10.0 * 1024.0 * 1024.0;

/// What the banner under the table says.
#[derive(Debug, Clone, PartialEq)]
pub enum FontsState {
    Idle,
    /// The file's name, how much is sent and its size, in bytes.
    Uploading(String, f64, f64),
    /// Not a TTF, OTF, WOFF or WOFF2 (F-415), or too big (F-413).
    Refused(String, String),
    /// The upload stopped: the file's name and the code.
    UploadFailed(String, String),
    /// The family name of the font just added.
    Uploaded(String),
    Applying,
    Applied,
    ApplyFailed(String),
}

/// The fonts picked on the screen, by (kind, script).
pub type Picks = BTreeMap<(String, String), String>;

pub fn picks_of(s: &FontSettings) -> Picks {
    let mut p = Picks::new();
    for kind in KINDS {
        for script in ["latin", "arabic"] {
            p.insert((kind.into(), script.into()), s.font_for(kind, script));
        }
    }
    p
}

/// What Apply sends: only what differs from the defaults (no row means the default).
pub fn choices_of(p: &Picks) -> Vec<FontChoice> {
    p.iter()
        .filter(|((k, s), f)| default_font(k, s) != f.as_str())
        .map(|((k, s), f)| FontChoice {
            kind: k.clone(),
            script: s.clone(),
            font: f.clone(),
        })
        .collect()
}

/// Whether a file can be sent, from its name and size: the F code otherwise.
pub fn refused(name: &str, size: f64) -> Option<&'static str> {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_ascii_lowercase())
        .unwrap_or_default();
    if !matches!(ext.as_str(), "ttf" | "otf" | "woff" | "woff2") {
        Some("F-415")
    } else if size <= 0.0 || size > LIMIT {
        Some("F-413")
    } else {
        None
    }
}

/// The fonts a kind of text can use: its bundled one (and the wordmark for the club
/// name), then the uploaded ones, oldest first.
fn options(s: &FontSettings, kind: &str, script: &str) -> Vec<String> {
    let mut o = Vec::new();
    if kind == "club_name" {
        o.push("wordmark".to_string());
        o.push(
            if script == "arabic" {
                "plex_sans_arabic"
            } else {
                "plex_sans"
            }
            .to_string(),
        );
    } else {
        o.push(default_font(kind, script).to_string());
    }
    o.extend(
        s.fonts
            .iter()
            .filter(|f| f.offered(kind, script))
            .map(|f| f.id.clone()),
    );
    o
}

/// The kinds "Use for all texts" sets with this font: every kind but the club name the
/// font is offered for (all of them for a bundled font).
fn all_kinds(s: &FontSettings, font: &str, script: &str) -> Vec<&'static str> {
    KINDS
        .iter()
        .copied()
        .filter(|k| *k != "club_name")
        .filter(|k| s.uploaded(font).is_none_or(|f| f.offered(k, script)))
        .collect()
}

/// What the upload dialog sends: the ticked languages and kinds, or None when either
/// is empty.
pub fn uses_of(langs: &[bool; 2], kinds: &[bool; 7]) -> Option<(Vec<String>, Vec<String>)> {
    let scripts: Vec<String> = ["latin", "arabic"]
        .iter()
        .zip(langs)
        .filter(|(_, on)| **on)
        .map(|(s, _)| s.to_string())
        .collect();
    let kinds: Vec<String> = KINDS
        .iter()
        .zip(kinds)
        .filter(|(_, on)| **on)
        .map(|(k, _)| k.to_string())
        .collect();
    (!scripts.is_empty() && !kinds.is_empty()).then_some((scripts, kinds))
}

fn font_name(lang: Lang, s: &FontSettings, font: &str) -> String {
    match font {
        "wordmark" => t(lang, "fonts-wordmark", None),
        "plex_sans" => "IBM Plex Sans".into(),
        "plex_sans_arabic" => "IBM Plex Sans Arabic".into(),
        "plex_mono" => "IBM Plex Mono".into(),
        id => s.uploaded(id).map(|f| f.family.clone()).unwrap_or_default(),
    }
}

fn font_caption(lang: Lang, s: &FontSettings, font: &str) -> String {
    match s.uploaded(font) {
        Some(f) => {
            let mut a = FluentArgs::new();
            a.set(
                "day",
                Day::parse(&f.added_on)
                    .map(|d| d.short_with_weekday(lang))
                    .unwrap_or_default(),
            );
            t(lang, "fonts-uploaded-on", Some(&a))
        }
        None if font == "wordmark" => t(lang, "fonts-wordmark-note", None),
        None => t(lang, "fonts-bundled", None),
    }
}

/// The CSS family a preview is drawn in.
fn preview_family(s: &FontSettings, font: &str, arabic: bool) -> String {
    crate::fonts::family(s, font, arabic)
}

/// One font menu: the fonts in two lines each, and "Use for all texts" under them for
/// every kind but the club name. A menu under the field on PC, a sheet on a phone.
#[component]
fn FontMenu(
    kind: &'static str,
    script: &'static str,
    settings: Signal<FontSettings>,
    picks: RwSignal<Picks>,
    all: RwSignal<Option<(String, String)>>,
    open: RwSignal<bool>,
    phone: bool,
    #[prop(into)] title: Signal<String>,
    /// Debug pages: "Use for all texts" already ticked, as the pick frame shows it.
    #[prop(optional)]
    ticked: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let for_all = RwSignal::new(ticked);
    let pick = move |font: String| {
        let s = settings.get_untracked();
        picks.update(|p| {
            if for_all.get_untracked() && kind != "club_name" {
                for k in all_kinds(&s, &font, script) {
                    p.insert((k.into(), script.into()), font.clone());
                }
            } else {
                p.insert((kind.into(), script.into()), font.clone());
            }
        });
        if for_all.get_untracked() && kind != "club_name" {
            all.set(Some((script.into(), font)));
        }
        open.set(false);
    };
    let rows = move || {
        let lang = ui.lang.get();
        let s = settings.get();
        let now = picks.with(|p| {
            p.get(&(kind.into(), script.into()))
                .cloned()
                .unwrap_or_default()
        });
        options(&s, kind, script)
            .into_iter()
            .map(|font| {
                let chosen = font == now;
                let f2 = font.clone();
                view! {
                    <button type="button" role="option" class="fonts-option"
                        aria-selected=if chosen { "true" } else { "false" }
                        on:click=move |_| pick(f2.clone())>
                        <span class="t-body">{font_name(lang, &s, &font)}</span>
                        <span class="t-caption">{font_caption(lang, &s, &font)}</span>
                    </button>
                }
            })
            .collect_view()
    };
    let every = move || {
        (kind != "club_name").then(|| {
            let lang = ui.lang.get();
            view! {
                <label class="fonts-every">
                    <span class="check">
                        <input type="checkbox" class="check-input" prop:checked=move || for_all.get()
                            on:change=move |ev| for_all.set(event_target_checked(&ev)) />
                        <span class="check-box" aria-hidden="true">
                            <Show when=move || for_all.get()><IconView icon=Icon::Check size=18 /></Show>
                        </span>
                    </span>
                    <span class="fonts-every-text">
                        <span class="t-body">{t(lang, "fonts-all", None)}</span>
                        <span class="t-caption">{t(lang, if script == "arabic" { "fonts-all-arabic" } else { "fonts-all-latin" }, None)}</span>
                    </span>
                </label>
            }
        })
    };
    if phone {
        return view! {
            <Sheet open=open title=title>
                <div class="fonts-menu-sheet" role="listbox" aria-label=title>{rows}{every}</div>
            </Sheet>
        }
        .into_any();
    }
    view! {
        <Show when=move || open.get()>
            <div class="menu-away" on:click=move |_| open.set(false)></div>
            <div class="menu fonts-menu" role="listbox" aria-label=title
                on:keydown=move |ev: leptos::ev::KeyboardEvent| if ev.key() == "Escape" { open.set(false) }>
                {rows}
                {every}
            </div>
        </Show>
    }
    .into_any()
}

/// One field: the picked font's name and a chevron; it opens the font menu.
#[component]
fn FontField(
    kind: &'static str,
    script: &'static str,
    settings: Signal<FontSettings>,
    picks: RwSignal<Picks>,
    all: RwSignal<Option<(String, String)>>,
    phone: bool,
    #[prop(optional)] start_open: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(start_open);
    let name = move || {
        let s = settings.get();
        picks.with(|p| {
            p.get(&(kind.to_string(), script.to_string()))
                .map(|f| font_name(ui.lang.get(), &s, f))
                .unwrap_or_default()
        })
    };
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("kind", t(lang, &format!("fonts-kind-{kind}"), None));
        a.set(
            "script",
            t(
                lang,
                if script == "arabic" {
                    "fonts-arabic"
                } else {
                    "fonts-latin"
                },
                None,
            ),
        );
        t(lang, "fonts-menu-title", Some(&a))
    });
    view! {
        <div class="menu-anchor fonts-field" class:fonts-field-end=script == "arabic">
            <button type="button" class="field-box field-select t-body" aria-haspopup="listbox"
                aria-label=title
                aria-expanded=move || if open.get() { "true" } else { "false" }
                on:click=move |_| open.update(|o| *o = !*o)>
                <span class="field-input">{name}</span>
                <IconView icon=Icon::ChevronDown size=20 />
            </button>
            <FontMenu kind=kind script=script settings=settings picks=picks all=all open=open phone=phone title=title ticked=start_open />
        </div>
    }
}

#[component]
pub fn Fonts(
    settings: Signal<FontSettings>,
    state: RwSignal<FontsState>,
    phone: bool,
    /// The file, with the languages and kinds of text ticked for it.
    on_upload: Callback<(web_sys::File, Vec<String>, Vec<String>)>,
    on_apply: Callback<Vec<FontChoice>>,
    on_reset: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// Debug pages: the menu open on this (kind, script), the reset dialog open, "Use for
    /// all texts" already used with this font.
    #[prop(default = None)]
    open_menu: Option<(&'static str, &'static str)>,
    #[prop(optional)] reset_open: bool,
    #[prop(default = None)] all_set: Option<(String, String)>,
    /// Debug pages: the upload dialog open, with these ticked (languages, kinds) and the
    /// "tick at least one" line shown.
    #[prop(default = None)]
    upload_open: Option<([bool; 2], [bool; 7], bool)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let picks = RwSignal::new(picks_of(&settings.get_untracked()));
    // Saved settings arriving (after a load, an Apply or a Reset) replace what is picked.
    // (The first run is skipped: the picks above are already made from them.)
    Effect::new(move |prev: Option<()>| {
        let s = settings.get();
        if prev.is_some() {
            picks.set(picks_of(&s));
        }
    });
    if let Some((script, font)) = &all_set {
        let s = settings.get_untracked();
        picks.update(|p| {
            for k in all_kinds(&s, font, script) {
                p.insert((k.into(), script.clone()), font.clone());
            }
        });
    }
    let all = RwSignal::new(all_set);
    let reset = RwSignal::new(reset_open);
    let input = NodeRef::<leptos::html::Input>::new();
    let (start_langs, start_kinds, start_err) = upload_open.unwrap_or_default();
    let up_open = RwSignal::new(upload_open.is_some());
    let up_langs = RwSignal::new(start_langs);
    let up_kinds = RwSignal::new(start_kinds);
    let up_err = RwSignal::new(start_err);

    let on_pick = move |_| {
        let Some(el) = input.get_untracked() else {
            return;
        };
        let Some(file) = el.files().and_then(|l| l.get(0)) else {
            return;
        };
        el.set_value("");
        // One upload at a time: the banner shows the one going.
        if matches!(state.get_untracked(), FontsState::Uploading(..)) {
            return;
        }
        all.set(None);
        let Some((scripts, kinds)) = uses_of(&up_langs.get_untracked(), &up_kinds.get_untracked())
        else {
            return;
        };
        match refused(&file.name(), file.size()) {
            Some(code) => state.set(FontsState::Refused(file.name(), code.into())),
            None => on_upload.run((file, scripts, kinds)),
        }
    };
    let busy_apply = Signal::derive(move || state.get() == FontsState::Applying);
    let apply = Callback::new(move |_| {
        all.set(None);
        on_apply.run(choices_of(&picks.get_untracked()));
    });
    let reset_now = Callback::new(move |_| {
        reset.set(false);
        all.set(None);
        on_reset.run(());
    });

    let all_banner = move || {
        all.get().map(|(script, font)| {
            let lang = ui.lang.get();
            let mut a = FluentArgs::new();
            a.set("family", font_name(lang, &settings.get(), &font));
            view! {
                <p class="form-message t-label-regular fonts-all-set" role="status">
                    <IconView icon=Icon::Alert size=20 />
                    <span>{t(lang, if script == "arabic" { "fonts-all-set-arabic" } else { "fonts-all-set" }, Some(&a))}</span>
                </p>
            }
        })
    };
    let banner = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        let (class, icon, key) = match state.get() {
            FontsState::Idle | FontsState::Applying => return None,
            FontsState::Uploading(name, sent, total) => {
                a.set("name", name);
                a.set("sent", format!("{:.1}", sent / 1_048_576.0));
                a.set("total", format!("{:.1}", total / 1_048_576.0));
                ("form-message", Icon::Alert, "fonts-uploading")
            }
            FontsState::Refused(name, code) => {
                a.set("name", name);
                let key = if code == "F-413" {
                    "fonts-too-big"
                } else {
                    "fonts-wrong"
                };
                a.set("code", code);
                ("form-message form-message-error", Icon::Alert, key)
            }
            FontsState::UploadFailed(name, code) => {
                a.set("name", name);
                a.set("code", code);
                (
                    "form-message form-message-error",
                    Icon::Alert,
                    "fonts-upload-failed",
                )
            }
            FontsState::Uploaded(family) => {
                a.set("family", family);
                (
                    "form-message form-message-success",
                    Icon::Check,
                    "fonts-added",
                )
            }
            FontsState::Applied => (
                "form-message form-message-success",
                Icon::Check,
                "fonts-applied",
            ),
            FontsState::ApplyFailed(code) => {
                a.set("code", code);
                (
                    "form-message form-message-error",
                    Icon::Alert,
                    "fonts-apply-failed",
                )
            }
        };
        let role = if class.contains("error") {
            "alert"
        } else {
            "status"
        };
        Some(view! {
            <p class=format!("{class} t-label-regular fonts-banner") role=role>
                <IconView icon=icon size=20 />
                <span>{t(lang, key, Some(&a))}</span>
            </p>
        })
    };

    // A kind of text: its name and a preview in the picked font of the screen's script.
    let preview = move |kind: &'static str| {
        let lang = ui.lang.get();
        let arabic = lang == Lang::Ar;
        let script = if arabic { "arabic" } else { "latin" };
        let s = settings.get();
        let font = picks.with(|p| {
            p.get(&(kind.into(), script.into()))
                .cloned()
                .unwrap_or_default()
        });
        let (class, text) = match kind {
            "club_name" => (
                "t-headline",
                if arabic {
                    "وميض".to_string()
                } else {
                    "WAMEEDH".to_string()
                },
            ),
            "large_titles" => ("t-title", t(lang, "fonts-preview-large_titles", None)),
            "headings" => ("t-headline", t(lang, "fonts-preview-headings", None)),
            "buttons" => ("t-body-strong", t(lang, "fonts-preview-buttons", None)),
            "labels" => ("t-label-regular", t(lang, "fonts-preview-labels", None)),
            "codes" => ("t-body fonts-code", "W-0142  14:00".to_string()),
            _ => ("t-body", t(lang, "fonts-preview-body", None)),
        };
        // The drawn wordmark is artwork, never a typeface: its row previews the name in
        // the screen's own font, as Figma does.
        let style = if font == "wordmark" {
            String::new()
        } else {
            format!("font-family: {}", preview_family(&s, &font, arabic))
        };
        view! { <p class=format!("fonts-preview {class}") style=style>{text}</p> }
    };
    let field = move |kind: &'static str, script: &'static str| {
        let start_open = open_menu == Some((kind, script));
        view! { <FontField kind=kind script=script settings=settings picks=picks all=all phone=phone start_open=start_open /> }
    };
    let rows = move || {
        KINDS
            .iter()
            .map(|kind| {
                let kind: &'static str = kind;
                let name = move || t(ui.lang.get(), &format!("fonts-kind-{kind}"), None);
                if phone {
                    view! {
                        <div class="fonts-row">
                            <div class="fonts-kind">
                                <p class="t-body">{name}</p>
                                {move || preview(kind)}
                            </div>
                            <div class="fonts-pair">
                                <div><p class="t-label-regular fonts-script">{tr("fonts-latin")}</p>{field(kind, "latin")}</div>
                                <div><p class="t-label-regular fonts-script">{tr("fonts-arabic")}</p>{field(kind, "arabic")}</div>
                            </div>
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="fonts-row" role="row">
                            <p class="t-body fonts-c1" role="cell">{name}</p>
                            <div class="fonts-c2" role="cell">{move || preview(kind)}</div>
                            <div class="fonts-c3" role="cell">{field(kind, "latin")}</div>
                            <div class="fonts-c3" role="cell">{field(kind, "arabic")}</div>
                        </div>
                    }
                    .into_any()
                }
            })
            .collect_view()
    };

    let upload = move || {
        view! {
            <input type="file" accept=".ttf,.otf,.woff,.woff2,font/ttf,font/otf,font/woff,font/woff2" hidden node_ref=input on:change=on_pick />
            <Button label=tr("fonts-upload") kind=ButtonKind::Secondary
                on_click=Callback::new(move |_| {
                    up_langs.set([false; 2]);
                    up_kinds.set([false; 7]);
                    up_err.set(false);
                    up_open.set(true);
                }) />
        }
    };
    // "Choose the file": with a language and a kind ticked, the file picker opens (from
    // this click, so the browser allows it).
    let choose = Callback::new(move |_| {
        if uses_of(&up_langs.get_untracked(), &up_kinds.get_untracked()).is_none() {
            up_err.set(true);
            return;
        }
        up_open.set(false);
        if let Some(el) = input.get_untracked() {
            el.click();
        }
    });
    let tick = move |label: String, on: Signal<bool>, set: Callback<bool>| {
        view! {
            <label class="fonts-every fonts-tick">
                <span class="check">
                    <input type="checkbox" class="check-input" prop:checked=move || on.get()
                        on:change=move |ev| { set.run(event_target_checked(&ev)); up_err.set(false); } />
                    <span class="check-box" aria-hidden="true">
                        <Show when=move || on.get()><IconView icon=Icon::Check size=18 /></Show>
                    </span>
                </span>
                <span class="t-body">{label}</span>
            </label>
        }
    };
    let upload_form = move || {
        let lang = ui.lang.get();
        let langs = [("fonts-up-latin", 0usize), ("fonts-up-arabic", 1)]
            .into_iter()
            .map(|(key, i)| {
                tick(
                    t(lang, key, None),
                    Signal::derive(move || up_langs.get()[i]),
                    Callback::new(move |v| up_langs.update(|l| l[i] = v)),
                )
            })
            .collect_view();
        let kinds = KINDS
            .iter()
            .enumerate()
            .map(|(i, k)| {
                tick(
                    t(lang, &format!("fonts-kind-{k}"), None),
                    Signal::derive(move || up_kinds.get()[i]),
                    Callback::new(move |v| up_kinds.update(|l| l[i] = v)),
                )
            })
            .collect_view();
        view! {
            <div class="fonts-up">
                <div role="group" aria-label=t(lang, "fonts-up-langs", None)>
                    <p class="t-label fonts-up-label">{t(lang, "fonts-up-langs", None)}</p>
                    {langs}
                </div>
                <div role="group" aria-label=t(lang, "fonts-up-kinds", None)>
                    <p class="t-label fonts-up-label">{t(lang, "fonts-up-kinds", None)}</p>
                    {kinds}
                </div>
                <Show when=move || up_err.get()>
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=20 />
                        <span>{move || t(ui.lang.get(), "fonts-up-none", None)}</span>
                    </p>
                </Show>
            </div>
        }
    };
    let apply_reset = move || {
        view! {
            <Button label=tr("fonts-apply") busy=busy_apply on_click=apply />
            <Button label=tr("fonts-reset") kind=ButtonKind::Quiet on_click=Callback::new(move |_| reset.set(true)) />
        }
    };

    view! {
        <div class="fonts" class:fonts-phone=phone>
            <div class="fonts-body">
                {phone.then(|| on_back.map(|cb| view! {
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=cb /></nav>
                }))}
                <h1 class="t-large-title">{tr("fonts-title")}</h1>
                <p class="t-body fonts-lead">{tr("fonts-lead")}</p>
                {all_banner}
                <div class="fonts-table" role=(!phone).then_some("table")>
                    {(!phone).then(|| view! {
                        <div class="fonts-head t-label" role="row">
                            <p class="fonts-c1" role="columnheader">{tr("fonts-col-kind")}</p>
                            <p class="fonts-c2" role="columnheader">{tr("fonts-col-preview")}</p>
                            <p class="fonts-c3" role="columnheader">{tr("fonts-latin")}</p>
                            <p class="fonts-c3" role="columnheader">{tr("fonts-arabic")}</p>
                        </div>
                    })}
                    {rows}
                </div>
                {banner}
                // On a phone the bar holds Upload, as drawn; Apply and Reset all close the list.
                <div class="fonts-actions">{(!phone).then(upload)}{apply_reset()}</div>
            </div>
            {phone.then(|| view! { <div class="fonts-bar">{upload()}</div> })}
            <Sheet open=up_open title=tr("fonts-upload") body=tr("fonts-up-body") form=true confirm_dialog=true tall=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| up_open.set(false)) />
                    <Button label=tr("fonts-up-choose") on_click=choose />
                }.into_any())>
                {upload_form}
            </Sheet>
            <Sheet open=reset title=tr("fonts-reset-title") body=tr("fonts-reset-body") form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| reset.set(false)) />
                    <Button label=tr("fonts-reset") on_click=reset_now />
                }.into_any()) />
        </div>
    }
}

/// Sends a font file to the club Drive with the upload's progress in the banner, then
/// has the server record it; `done` reloads the list.
pub fn upload_font(
    supa: wameedh_supa::Supa,
    session: wameedh_supa::auth::Session,
    file: web_sys::File,
    uses: (Vec<String>, Vec<String>),
    state: RwSignal<FontsState>,
    done: Callback<()>,
) {
    use wasm_bindgen::JsCast;
    use wasm_bindgen::closure::Closure;
    let name = file.name();
    let total = file.size();
    state.set(FontsState::Uploading(name.clone(), 0.0, total));
    leptos::task::spawn_local(async move {
        let fail = |code: &str| state.set(FontsState::UploadFailed(name.clone(), code.into()));
        let url = match supa.font_upload_link(&session, &name, total as u64).await {
            Ok(u) => u,
            Err(code) => {
                if matches!(code.as_str(), "F-413" | "F-415") {
                    state.set(FontsState::Refused(name.clone(), code.as_str().into()));
                } else {
                    fail(code.as_str());
                }
                return;
            }
        };
        let Ok(xhr) = web_sys::XmlHttpRequest::new() else {
            fail("F-500");
            return;
        };
        if xhr.open_with_async("PUT", &url, true).is_err() {
            fail("F-500");
            return;
        }
        let mime = match name
            .rsplit_once('.')
            .map(|(_, e)| e.to_ascii_lowercase())
            .as_deref()
        {
            Some("otf") => "font/otf",
            Some("woff") => "font/woff",
            Some("woff2") => "font/woff2",
            _ => "font/ttf",
        };
        let _ = xhr.set_request_header("Content-Type", mime);
        let shown = name.clone();
        let progress =
            Closure::<dyn FnMut(web_sys::ProgressEvent)>::new(move |ev: web_sys::ProgressEvent| {
                state.set(FontsState::Uploading(shown.clone(), ev.loaded(), total));
            });
        if let Ok(up) = xhr.upload() {
            up.set_onprogress(Some(progress.as_ref().unchecked_ref()));
        }
        let ended = js_sys::Promise::new(&mut |resolve, _| {
            xhr.set_onloadend(Some(&resolve));
        });
        if xhr.send_with_opt_blob(Some(&file)).is_err() {
            fail("F-500");
            return;
        }
        let _ = wasm_bindgen_futures::JsFuture::from(ended).await;
        drop(progress);
        let status = xhr.status().unwrap_or(0);
        if !(200..300).contains(&status) {
            fail(if status == 403 { "F-502" } else { "F-500" });
            return;
        }
        let id = xhr
            .response_text()
            .ok()
            .flatten()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v["id"].as_str().map(str::to_string));
        let Some(id) = id else {
            fail("F-500");
            return;
        };
        match supa.finish_font_upload(&session, &id).await {
            Ok((font, family)) => {
                // Until its uses are saved the font is offered everywhere, never applied.
                match supa.set_font_uses(&session, &font, &uses.0, &uses.1).await {
                    Ok(()) => state.set(FontsState::Uploaded(family)),
                    Err(code) => fail(code.as_str()),
                }
                done.run(());
            }
            Err(code) => fail(code.as_str()),
        }
    });
}

/// Figma's fonts: Noto Sans and Rubik uploaded, nothing picked yet.
#[cfg(debug_assertions)]
pub fn sample() -> FontSettings {
    serde_json::from_value(serde_json::json!({
        "fonts": [
            { "id": "00000000-0000-7000-8000-000000000a01", "family": "Noto Sans", "format": "truetype", "added_on": "2026-12-07" },
            { "id": "00000000-0000-7000-8000-000000000a02", "family": "Rubik", "format": "truetype", "added_on": "2026-12-09",
              "scripts": ["latin", "arabic"], "kinds": ["large_titles", "headings", "body", "buttons", "labels", "codes"] }
        ],
        "choices": []
    }))
    .unwrap()
}

/// The debug page `#fonts-<full|pick|uploading|wrong|uploaded|applying|applied|all|reset|upload|uploadnone>`.
#[cfg(debug_assertions)]
#[component]
pub fn FontsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let rubik = "00000000-0000-7000-8000-000000000a02".to_string();
    let st = match state.as_str() {
        "uploading" => FontsState::Uploading(
            "Amiri-Regular.ttf".into(),
            1.1 * 1_048_576.0,
            2.4 * 1_048_576.0,
        ),
        "wrong" => FontsState::Refused("Amiri.zip".into(), "F-415".into()),
        "uploaded" => FontsState::Uploaded("Amiri".into()),
        "applying" => FontsState::Applying,
        "applied" => FontsState::Applied,
        _ => FontsState::Idle,
    };
    let state = StoredValue::new(state);
    let st = StoredValue::new(st);
    let rubik = StoredValue::new(rubik);
    let screen = move |phone: bool| {
        let s = state.get_value();
        let fs = RwSignal::new(st.get_value());
        let reset_open = s == "reset";
        let open_menu = (s == "pick").then_some(("body", "latin"));
        let all_set = (s == "all").then(|| ("latin".to_string(), rubik.get_value()));
        // As drawn: Latin, headings and body text ticked (Arabic in Arabic); nothing ticked
        // with the line.
        let arabic = expect_context::<Ui>().lang.get_untracked() == Lang::Ar;
        let upload_open = match s.as_str() {
            "upload" => Some((
                [!arabic, arabic],
                [false, false, true, true, false, false, false],
                false,
            )),
            "uploadnone" => Some(([false; 2], [false; 7], true)),
            _ => None,
        };
        view! {
            <Fonts settings=Signal::stored(sample()) state=fs phone=phone
                on_upload=Callback::new(|_| ()) on_apply=Callback::new(move |_| fs.set(FontsState::Applied))
                on_reset=Callback::new(|_| ()) on_back=Callback::new(|_| ())
                open_menu=open_menu reset_open=reset_open all_set=all_set upload_open=upload_open />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("settings")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_font_files_under_10_mb_go() {
        assert_eq!(refused("Amiri.zip", 100.0), Some("F-415"));
        assert_eq!(refused("Amiri-Regular.TTF", 100.0), None);
        assert_eq!(refused("Big.woff2", 11.0 * 1024.0 * 1024.0), Some("F-413"));
    }

    #[test]
    fn the_upload_needs_a_language_and_a_kind() {
        assert_eq!(uses_of(&[false; 2], &[true; 7]), None);
        assert_eq!(uses_of(&[true, false], &[false; 7]), None);
        let (s, k) = uses_of(
            &[false, true],
            &[false, false, true, true, false, false, false],
        )
        .unwrap();
        assert_eq!(s, vec!["arabic"]);
        assert_eq!(k, vec!["headings", "body"]);
    }

    #[test]
    fn apply_sends_only_what_differs() {
        let mut p = picks_of(&FontSettings::default());
        assert!(choices_of(&p).is_empty());
        p.insert(("body".into(), "arabic".into()), "x".into());
        assert_eq!(choices_of(&p).len(), 1);
    }
}
