//! P0.33 Powers list (PC 33:4557, phone 455:8968; loading 132:59850 / 455:9860, error
//! 132:60056 / 455:10063): every power in the catalogue's order, its one-line
//! description, who edits it club-wide, how many view it, and who holds it for one
//! workshop or event. Names come from the catalogue, so a new power shows up by itself
//! (12 Dec). The app admin and titles with every power hold everything and are left out.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::people::{Catalogue, PowerHolders};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PowersState {
    Loading,
    Error(String),
    Ready(Vec<PowerHolders>),
}

#[component]
pub fn PowersList(
    #[prop(into)] state: Signal<PowersState>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    phone: bool,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));

    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            PowersState::Loading => view! {
                <div class="powers-skeleton">{(0..8).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            PowersState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "powers-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            PowersState::Ready(rows) => {
                let cat = catalogue.get();
                let tag = lang.tag();
                // The catalogue's order; a row the catalogue doesn't know yet keeps its key.
                let rows = rows
                    .into_iter()
                    .map(|r| {
                        let info = cat.powers.iter().find(|p| p.key == r.key);
                        let name = info.map(|p| p.name.pick(tag).to_string()).unwrap_or_else(|| r.key.clone());
                        let desc = info
                            .and_then(|p| p.description.as_ref())
                            .map(|d| d.pick(tag).to_string())
                            .filter(|d| !d.is_empty());
                        let edit = r.edit.join(", ");
                        let events = r.events.join(", ");
                        view! {
                            <div class="powers-row" role="row">
                                <span class="powers-name" role="cell">
                                    <span class="t-label">{name}</span>
                                    {desc.map(|d| view! { <span class="powers-desc t-caption">{d}</span> })}
                                </span>
                                <span class="t-body" role="cell">{edit}</span>
                                <span class="t-body powers-count" role="cell">{r.view.to_string()}</span>
                                <span class="t-body" role="cell">{events}</span>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="powers-table" role="table">
                        <div class="powers-row powers-head t-caption" role="row">
                            <span role="columnheader">{t(lang, "person-col-power", None)}</span>
                            <span role="columnheader">{t(lang, "powers-can-edit", None)}</span>
                            <span role="columnheader">{t(lang, "powers-can-view", None)}</span>
                            <span role="columnheader">{t(lang, "powers-per-event", None)}</span>
                        </div>
                        {rows}
                    </div>
                }
                .into_any()
            }
        }
    };

    view! {
        <div class="powers" class:powers-phone=phone>
            {on_back.filter(|_| phone).map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            <h1 class="t-large-title powers-title">{tr("powers-title")}</h1>
            <p class="t-body powers-lead">{tr("powers-lead")}</p>
            {body}
        </div>
    }
}

/// The debug page `#powers-<full|loading|error>`: Figma's rows (33:4557).
#[cfg(debug_assertions)]
#[component]
pub fn PowersListPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [ { "key": "workshops", "sort": 1, "name": { "en": "Workshops", "fr": "Ateliers", "ar": "الورشات" } } ],
        "powers": [
            { "key": "workshops", "sort": 1, "per_event": true, "grp": "workshops",
              "name": { "en": "Workshops and applicants", "fr": "Ateliers et candidats", "ar": "الورشات والمترشحون" },
              "description": { "en": "Workshops and events, their applications and their team.", "fr": "Les ateliers et événements, leurs candidatures et leur équipe.", "ar": "الورشات والفعاليات وطلباتها وفريقها." } },
            { "key": "attendance", "sort": 2, "per_event": true, "grp": "workshops",
              "name": { "en": "Attendance", "fr": "Présence", "ar": "الحضور" },
              "description": { "en": "Scanning tickets and marking who came.", "fr": "Scanner les tickets et noter qui est venu.", "ar": "مسح التذاكر وتسجيل من حضر." } },
            { "key": "people", "sort": 3, "per_event": false, "grp": "workshops",
              "name": { "en": "People and profile answers", "fr": "Personnes et réponses du profil", "ar": "الأشخاص وإجابات الملف" },
              "description": { "en": "Everyone’s profile, contacts and answers.", "fr": "Le profil, les contacts et les réponses de chacun.", "ar": "ملف كل شخص وجهات اتصاله وإجاباته." } },
            { "key": "titles", "sort": 4, "per_event": false, "grp": "workshops",
              "name": { "en": "Titles and powers", "fr": "Titres et pouvoirs", "ar": "الألقاب والصلاحيات" },
              "description": { "en": "Who holds which title and which powers.", "fr": "Qui a quel titre et quels pouvoirs.", "ar": "من يحمل أي لقب وأي صلاحيات." } },
            { "key": "pictures", "sort": 5, "per_event": true, "grp": "workshops",
              "name": { "en": "Pictures and tags", "fr": "Photos et tags", "ar": "الصور والوسوم" },
              "description": { "en": "Uploading, hiding and tagging pictures.", "fr": "Ajouter, masquer et taguer les photos.", "ar": "رفع الصور وإخفاؤها ووسمها." } },
            { "key": "inventory", "sort": 6, "per_event": false, "grp": "workshops",
              "name": { "en": "Inventory", "fr": "Inventaire", "ar": "المخزون" },
              "description": { "en": "Components, loans and stock.", "fr": "Composants, prêts et stock.", "ar": "المكونات والإعارات والمخزون." } },
            { "key": "points", "sort": 7, "per_event": false, "grp": "workshops",
              "name": { "en": "Points", "fr": "Points", "ar": "النقاط" },
              "description": { "en": "Points given by hand and the year recap.", "fr": "Les points donnés à la main et le bilan de l’année.", "ar": "النقاط الممنوحة يدويًا وحصيلة السنة." } }
        ]
    }))
    .unwrap();
    let rows: Vec<PowerHolders> = serde_json::from_value(serde_json::json!([
        { "key": "workshops", "edit": ["Mahdi Haddad", "Lina Kaci"], "view": 3, "events": ["Ayoub Bensalem"] },
        { "key": "attendance", "edit": ["Lina Kaci"], "view": 2 },
        { "key": "people", "edit": ["Mahdi Haddad"], "view": 1 },
        { "key": "titles", "edit": ["Yacine Ouali"], "view": 1, "events": [] },
        { "key": "pictures", "edit": ["Amina Belkacem"], "view": 4 },
        { "key": "inventory", "edit": ["Ayoub Bensalem"], "view": 2 },
        { "key": "points", "view": 0 }
    ]))
    .unwrap();
    let st = match state.as_str() {
        "loading" => PowersState::Loading,
        "error" => PowersState::Error("D-503".into()),
        _ => PowersState::Ready(rows),
    };
    let st = StoredValue::new(st);
    let catalogue = StoredValue::new(catalogue);
    let screen = move |phone: bool| {
        view! {
            <PowersList state=st.get_value() catalogue=catalogue.get_value() phone=phone
                on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
