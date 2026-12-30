//! P4.10 Certificates, Designs (124:22427): every design there is, the standard one first,
//! each with its picture and who uses it. "Upload a design" and a row open P4.01.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::certificates::{Design, Designs, Layout};

use crate::app::Ui;
use crate::controls::{Button, IconButton, SkeletonRow};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::certificate_sheet::{CertificateSheet, Look, Words};
use crate::screens::contacts::offline_line;
use crate::shared::load::{Load, load_error};

fn sample() -> Words {
    Words {
        name: "Sara Meziane".into(),
        workshop: "Embedded Systems".into(),
        month: "December 2026".into(),
        role: "Mentor".into(),
        team: "Volt".into(),
        president: String::new(),
        code: "W-2026-0000".into(),
    }
}

/// "Uploaded by Rania Saidi, 2 Nov 2026. Used by Python for engineers"; what isn't known
/// isn't said.
pub fn design_line(lang: Lang, d: &Design) -> String {
    let mut a = FluentArgs::new();
    a.set(
        "day",
        Day::parse(&d.on)
            .map(|d| d.format(lang))
            .unwrap_or_default(),
    );
    a.set("by", d.by.clone().unwrap_or_default());
    let from = t(
        lang,
        if d.by.is_some() {
            "cs-by"
        } else {
            "cs-uploaded"
        },
        Some(&a),
    );
    let used = match d.used_by.as_slice() {
        [] => None,
        [one] => {
            let mut a = FluentArgs::new();
            a.set("what", one.clone());
            Some(t(lang, "cs-used-one", Some(&a)))
        }
        many => {
            let mut a = FluentArgs::new();
            a.set("n", many.len() as u32);
            Some(t(lang, "cs-used", Some(&a)))
        }
    };
    [Some(from), used]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .sentences()
}

#[component]
pub fn CertificateDesigns(
    #[prop(into)] state: Signal<Load<Designs>>,
    /// The pages read so far, by design.
    #[prop(into)]
    pages: Signal<HashMap<String, String>>,
    #[prop(into)] images: Signal<HashMap<String, String>>,
    #[prop(into)] fonts_ready: Signal<u32>,
    #[prop(into)] offline: Signal<bool>,
    on_new: Callback<()>,
    /// A design's id; None is the standard one.
    on_open: Callback<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// The way to the certificates and the feedback, for whoever has those powers too.
    #[prop(optional_no_strip)]
    tabs: Option<super::certificates_all::Tabs>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let row = move |id: Option<String>,
                    title: String,
                    line: String,
                    layout: Layout,
                    look: Signal<Look>| {
        let label = Signal::stored(title.clone());
        let words = sample();
        view! {
            <button type="button" class="cs-row" on:click=move |_| on_open.run(id.clone())>
                <span class="cs-picture" aria-hidden="true">
                    <CertificateSheet layout=Signal::stored(layout) look=look words=Signal::stored(words)
                        fonts_ready=fonts_ready label=label />
                </span>
                <span class="cs-words">
                    <span class="t-body-strong" dir="auto">{title}</span>
                    <span class="t-label-regular cs-line" dir="auto">{line}</span>
                </span>
                <IconView icon=Icon::Chevron size=20 />
            </button>
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="cs-list" aria-busy="true">
                    {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) => load_error(lang, "cs-error", code, on_retry),
            Load::Ready(all) => {
                let mut a = FluentArgs::new();
                a.set("n", all.standard_uses);
                let standard = [
                    Some("Wameedh".to_string()),
                    (all.standard_uses > 0).then(|| t(lang, "cs-used", Some(&a))),
                ]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .sentences();
                let fonts = StoredValue::new(all.fonts);
                view! {
                    <div class="cs-list">
                        {row(None, t(lang, "cd-standard", None), standard, Layout::standard(), Signal::stored(Look::default()))}
                        {all.designs.into_iter().map(|d| {
                            let id = d.id.clone();
                            let look = Signal::derive(move || Look {
                                page: Some(pages.with(|p| p.get(&id).cloned()).unwrap_or_default()),
                                fonts: fonts.get_value(),
                                images: images.get(),
                            });
                            row(Some(d.id.clone()), d.name.clone(), design_line(lang, &d), d.layout, look)
                        }).collect_view()}
                    </div>
                }
                .into_any()
            }
        }
    };
    let may_add = move || !phone && state.with(|s| matches!(s, Load::Ready(d) if d.may_edit));
    view! {
        <div class="cd" class:cd-phone=phone>
            <div class="cd-main cs-main">
                {phone.then(|| view! {
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
                })}
                <div class="cs-head">
                    <h1 class="t-large-title">{tr("tool-certificates")}</h1>
                    {move || may_add().then(|| view! { <Button label=tr("cs-upload") disabled=offline on_click=on_new /> })}
                </div>
                {tabs.map(|t| t.row())}
                {move || offline.get().then(|| offline_line(ui.lang.get(), None))}
                {list}
            </div>
        </div>
    }
}

/// `#certs-*`.
#[cfg(debug_assertions)]
#[component]
pub fn CertificateDesignsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let pc = use_pc().get_untracked();
    let kind = state.as_str();
    let picture = crate::screens::certificate_design::sample_page();
    let one = |id: &str, name: &str, by: &str, on: &str, used: &[&str]| Design {
        id: id.into(),
        name: name.into(),
        by: Some(by.into()),
        on: on.into(),
        used_by: used.iter().map(|u| u.to_string()).collect(),
        layout: Layout::first(true),
        ..Design::default()
    };
    let designs = if kind == "first" {
        vec![]
    } else {
        vec![
            one(
                "1",
                "Python for engineers",
                "Rania Saidi",
                "2026-11-02",
                &["Python for engineers"],
            ),
            one(
                "2",
                "Robotics contest 2027",
                "Rania Saidi",
                "2027-03-01",
                &["Robotics contest"],
            ),
            one(
                "3",
                if kind == "long" {
                    "Achievement, dark, for every competition the club takes part in outside the university, with the partners"
                } else {
                    "Achievement, dark"
                },
                "Meriem Talbi",
                "2027-02-10",
                &["Arduino Challenge", "Wameedh Expo 2027", "Robotics contest"],
            ),
        ]
    };
    let shown = match kind {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(Designs {
            may_edit: kind != "readonly",
            standard_uses: 6,
            designs,
            fonts: vec![],
        }),
    };
    let pages: HashMap<String, String> = ["1", "2", "3"]
        .iter()
        .map(|i| (i.to_string(), picture.clone()))
        .collect();
    let nothing = Callback::new(|()| ());
    let screen = view! {
        <CertificateDesigns state=Signal::stored(shown) pages=Signal::stored(pages) images=Signal::stored(HashMap::new())
            fonts_ready=Signal::stored(0) offline=Signal::stored(kind == "offline") on_new=nothing
            on_open=Callback::new(|_| ()) on_retry=nothing on_back=nothing phone=!pc />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Certificates])
            selected=RwSignal::new("certificates")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_design_says_who_uses_it() {
        let mut d = Design {
            on: "2026-11-02".into(),
            by: Some("Rania Saidi".into()),
            used_by: vec!["Python for engineers".into()],
            ..Design::default()
        };
        let line = |d: &Design| design_line(Lang::En, d).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            line(&d),
            "Uploaded by Rania Saidi, 2 Nov 2026. Used by Python for engineers"
        );
        d.used_by.push("Robotics contest".into());
        d.by = None;
        assert_eq!(line(&d), "Uploaded 2 Nov 2026. Used by 2 workshops");
        d.used_by.clear();
        assert_eq!(line(&d), "Uploaded 2 Nov 2026");
    }
}
