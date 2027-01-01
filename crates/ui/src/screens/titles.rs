//! P0.34 Titles (PC 34:4293 to 134:23122, phone 455:11340 to 455:12684): the titles and
//! who holds them, and an editor beside them (PC) or over them (phone): the name, shown
//! on the board, and the powers the title comes with (R73: holders have them while they
//! hold it). Only the name is required (R78). Titles are the app admin's.

use std::collections::BTreeMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::members::TeamName;
use wameedh_supa::people::{Catalogue, GivenPower, PowerInfo, TitleInfo};

use crate::app::Ui;
use crate::controls::menu::plain;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, OwnChoice, RowEnd, Select,
    SelectOption, Sheet, SkeletonRow, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::members::team_name;
use crate::screens::people::title_name;
use crate::screens::task_words::say;
use crate::shared::load::{Load, load_error};

pub type TitlesState = Load<Vec<TitleInfo>>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveState {
    Idle,
    Saving,
    /// Saved; how many hold the title.
    Saved(u32),
    Failed(String),
}

/// What Save sends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleSave {
    pub id: Option<String>,
    /// In English.
    pub name: String,
    /// In French and in Arabic; empty: none.
    pub others: [String; 2],
    pub on_board: bool,
    /// A team's id, the name of a new one, or empty for none.
    pub team: String,
    pub powers: Vec<GivenPower>,
}

/// The new title's editor is open.
pub const NEW: &str = "new";

/// Every power in the catalogue's order: groups in theirs, powers in theirs.
fn in_order(cat: &Catalogue) -> Vec<&PowerInfo> {
    cat.grouped().into_iter().flat_map(|(_, p)| p).collect()
}

/// The line under a title: who holds it, and how.
fn title_line(lang: Lang, ti: &TitleInfo) -> Option<String> {
    let mut a = FluentArgs::new();
    a.set("n", ti.holders);
    if ti.all_powers {
        return Some(t(lang, "titles-line-all", Some(&a)));
    }
    match (ti.holders, &ti.holder) {
        (0, _) => None,
        (1, Some(name)) if !ti.per_workshop => Some(name.clone()),
        _ if ti.per_workshop => Some(t(lang, "titles-line-workshop", Some(&a))),
        _ => Some(t(lang, "titles-line-people", Some(&a))),
    }
}

#[component]
fn TitleEditor(
    title: Option<TitleInfo>,
    catalogue: Catalogue,
    teams: Signal<Vec<TeamName>>,
    save: RwSignal<SaveState>,
    phone: bool,
    on_save: Callback<TitleSave>,
    on_delete: Callback<String>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let lang = ui.lang.get_untracked();
    let shown = title
        .as_ref()
        .map(|ti| title_name(lang, ti.builtin.as_deref(), &ti.name))
        .unwrap_or_default();
    // Each language's own box: what a built-in title is called there stands in it.
    let named = |to: Lang| {
        title.as_ref().map_or_else(String::new, |ti| {
            let word = title_name(to, ti.builtin.as_deref(), &ti.name);
            // The English name standing in for a missing one isn't one.
            let missing = to != Lang::En && word == ti.name && ti.builtin.is_none();
            if missing { String::new() } else { word }
        })
    };
    let [english, french, arabic] = [Lang::En, Lang::Fr, Lang::Ar].map(named);
    let name = RwSignal::new(english.clone());
    let in_french = RwSignal::new(french.clone());
    let in_arabic = RwSignal::new(arabic.clone());
    let own_words = title.as_ref().is_some_and(|ti| ti.builtin.is_some());
    let on_board = RwSignal::new(title.as_ref().is_some_and(|ti| ti.on_board));
    // P6.22: whoever holds the title is in this team.
    let team = RwSignal::new(
        title
            .as_ref()
            .and_then(|ti| ti.team.clone())
            .unwrap_or_default(),
    );
    let new_team = RwSignal::new(None::<String>);
    let team_options = Signal::derive(move || {
        let lang = ui.lang.get();
        let none = SelectOption {
            value: String::new(),
            label: t(lang, "titles-no-team", None),
        };
        let all = teams.get().into_iter().map(|m| SelectOption {
            value: m.id,
            label: team_name(lang, m.builtin.as_deref(), &m.name),
        });
        let new = new_team.get().map(|n| SelectOption {
            value: n.clone(),
            label: n,
        });
        std::iter::once(none)
            .chain(all)
            .chain(new)
            .collect::<Vec<_>>()
    });
    let own_team = OwnChoice {
        offer: Callback::new(move |typed: String| {
            let typed = typed.trim().to_string();
            let same = |o: &SelectOption| plain(&o.label) == plain(&typed);
            let there = typed.is_empty()
                || typed.chars().count() > 60
                || team_options.with(|o| o.iter().any(same));
            (!there).then(|| say(ui.lang.get(), "titles-add-team", [("team", typed)]))
        }),
        add: Callback::new(move |typed: String| {
            let typed = typed.trim().to_string();
            new_team.set(Some(typed.clone()));
            team.set(typed);
        }),
    };
    let name_error = RwSignal::new(None::<String>);
    let every = title.as_ref().is_some_and(|ti| ti.all_powers);
    let has: BTreeMap<String, (bool, bool)> = title
        .as_ref()
        .map(|ti| {
            ti.powers
                .iter()
                .map(|p| (p.key.clone(), (p.view, p.edit)))
                .collect()
        })
        .unwrap_or_default();
    let ticks: Vec<(String, String, RwSignal<bool>, RwSignal<bool>)> = in_order(&catalogue)
        .into_iter()
        .map(|p| {
            let (v, e) = has.get(&p.key).copied().unwrap_or((false, false));
            (
                p.key.clone(),
                p.name.pick(lang.tag()).to_string(),
                RwSignal::new(every || v),
                RwSignal::new(every || e),
            )
        })
        .collect();
    let ticks = StoredValue::new(ticks);
    let id = title.as_ref().map(|ti| ti.id.clone());
    let is_new = title.is_none();
    let deletable = title.as_ref().is_some_and(|ti| !ti.protected);
    let holders = title.as_ref().map(|ti| ti.holders).unwrap_or(0);
    let delete_open = RwSignal::new(false);
    // A built-in title keeps its stored name while its shown name isn't changed, so it
    // stays translated in every language.
    let stored = title.as_ref().map(|ti| ti.name.clone()).unwrap_or_default();
    let heading = {
        let shown = shown.clone();
        move || {
            if shown.is_empty() {
                t(ui.lang.get(), "titles-new", None)
            } else {
                shown.clone()
            }
        }
    };

    // Save is in view wherever the powers are scrolled to: what it says is at the top.
    let top = NodeRef::<leptos::html::H2>::new();
    let to_top = move || {
        if let Some(h) = top.get_untracked() {
            h.scroll_into_view();
        }
    };
    Effect::new(move |_| {
        if matches!(save.get(), SaveState::Saved(_) | SaveState::Failed(_)) {
            to_top();
        }
    });

    let id2 = id.clone();
    let save_now = move || {
        let typed = name.get_untracked().trim().to_string();
        if typed.is_empty() {
            name_error.set(Some(t(ui.lang.get_untracked(), "titles-name-needed", None)));
            to_top();
            return;
        }
        name_error.set(None);
        let same = !english.is_empty() && typed == english;
        let other = |typed: RwSignal<String>, was: &str| {
            let typed = typed.get_untracked().trim().to_string();
            // The app's own word for a built-in title isn't kept as if somebody wrote it.
            if own_words && same && typed == was {
                String::new()
            } else {
                typed
            }
        };
        let others = [other(in_french, &french), other(in_arabic, &arabic)];
        let sent = if same { stored.clone() } else { typed };
        let powers = ticks.with_value(|list| {
            list.iter()
                .filter(|(_, _, v, e)| v.get_untracked() || e.get_untracked())
                .map(|(k, _, v, e)| GivenPower {
                    key: k.clone(),
                    view: v.get_untracked(),
                    edit: e.get_untracked(),
                })
                .collect()
        });
        on_save.run(TitleSave {
            id: id2.clone(),
            name: sent,
            others,
            on_board: on_board.get_untracked(),
            team: team.get_untracked(),
            powers,
        });
    };

    let banner =
        move || {
            let lang = ui.lang.get();
            match save.get() {
                SaveState::Saved(n) => {
                    let mut a = FluentArgs::new();
                    a.set("n", n);
                    let key = if n == 0 {
                        "titles-saved-none"
                    } else {
                        "titles-saved"
                    };
                    Some(view! {
                    <p class="form-message form-message-success t-label-regular" role="status">
                        <IconView icon=Icon::Check size=18 />
                        <span>{t(lang, key, Some(&a))}</span>
                    </p>
                }.into_any())
                }
                SaveState::Failed(code) => {
                    let mut a = FluentArgs::new();
                    a.set("code", code);
                    Some(
                        view! {
                            <p class="form-message form-message-error t-label-regular" role="alert">
                                <IconView icon=Icon::Alert size=18 />
                                <span>{t(lang, "titles-failed", Some(&a))}</span>
                            </p>
                        }
                        .into_any(),
                    )
                }
                _ => None,
            }
        };

    let rows = move || {
        let lang = ui.lang.get();
        ticks.with_value(|list| {
            list.iter()
                .map(|(_, label, v, e)| {
                    let (v, e) = (*v, *e);
                    let mut a = FluentArgs::new();
                    a.set("power", label.clone());
                    view! {
                        <div class="give-power" role="row">
                            <span class="t-label" role="cell">{label.clone()}</span>
                            <span role="cell"><Checkbox checked=v label=Signal::stored(t(lang, "give-view-of", Some(&a))) disabled=every /></span>
                            <span role="cell"><Checkbox checked=e label=Signal::stored(t(lang, "give-edit-of", Some(&a))) disabled=every /></span>
                        </div>
                    }
                })
                .collect_view()
        })
    };

    let delete_title = {
        let shown = shown.clone();
        move || {
            let mut a = FluentArgs::new();
            a.set("title", shown.clone());
            t(ui.lang.get(), "titles-delete-title", Some(&a))
        }
    };
    let delete_body = move || {
        let mut a = FluentArgs::new();
        a.set("n", holders);
        let key = if holders == 0 {
            "titles-delete-body-none"
        } else {
            "titles-delete-body"
        };
        t(ui.lang.get(), key, Some(&a))
    };
    let id3 = id.clone();
    let delete_now = Callback::new(move |_| {
        delete_open.set(false);
        if let Some(i) = &id3 {
            on_delete.run(i.clone());
        }
    });

    view! {
        <section class="titles-editor" class:titles-editor-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_close />
                </nav>
            })}
            <div class="titles-scroll">
            <h2 class="t-large-title titles-editor-title" node_ref=top>{heading}</h2>
            {banner}
            <div class="qe-ltr"><TextField label=tr("titles-name") value=name error=Signal::derive(move || name_error.get()) autocomplete="off" /></div>
            <div class="qe-ltr"><TextField label=tr("titles-name-fr") value=in_french autocomplete="off" /></div>
            <div class="qe-ar"><TextField label=tr("titles-name-ar") value=in_arabic autocomplete="off" /></div>
            <ListCard>
                <ListRow title=tr("titles-on-board") end=RowEnd::Switch(on_board) />
            </ListCard>
            <Select label=tr("titles-team") options=team_options value=team search=tr("titles-team-search") own=own_team />
            <p class="t-body titles-lead">{tr("titles-powers-lead")}</p>
            <div class="give-powers titles-powers" role="table">
                <div class="give-power give-power-head t-caption" role="row">
                    <span role="columnheader">{tr("person-col-power")}</span>
                    <span role="columnheader">{tr("people-power-view")}</span>
                    <span role="columnheader">{tr("people-power-edit")}</span>
                </div>
                {rows}
            </div>
            </div>
            <div class="give-actions titles-actions">
                <Button label=tr("titles-save") busy=Signal::derive(move || save.get() == SaveState::Saving)
                    on_click=Callback::new(move |_| save_now()) />
                // Nothing to delete in one that isn't made yet.
                {if is_new {
                    Some(view! { <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=on_close /> })
                } else {
                    deletable.then(|| view! {
                        <Button label=tr("titles-delete") kind=ButtonKind::Quiet on_click=Callback::new(move |_| delete_open.set(true)) />
                    })
                }}
            </div>
            <Sheet open=delete_open title=Signal::derive(delete_title) body=Signal::derive(delete_body)
                form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| delete_open.set(false)) />
                    <Button label=tr("titles-delete-confirm") kind=ButtonKind::Destructive on_click=delete_now />
                }.into_any()) />
        </section>
    }
}

#[component]
pub fn Titles(
    #[prop(into)] state: Signal<TitlesState>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    /// The teams a title can be in.
    #[prop(into)]
    teams: Signal<Vec<TeamName>>,
    /// The title open in the editor: its id, `NEW`, or none.
    open: RwSignal<Option<String>>,
    save: RwSignal<SaveState>,
    phone: bool,
    on_save: Callback<TitleSave>,
    on_delete: Callback<String>,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let new_title = Callback::new(move |_| {
        save.set(SaveState::Idle);
        open.set(Some(NEW.into()));
    });

    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            TitlesState::Loading => view! {
                <div class="powers-skeleton">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            TitlesState::Error(code) => load_error(lang, "titles-error", code, on_retry),
            TitlesState::Ready(list) => view! {
                <ListCard>
                    {list.into_iter().map(|ti| {
                        let id = ti.id.clone();
                        let id2 = ti.id.clone();
                        let name = title_name(lang, ti.builtin.as_deref(), &ti.name);
                        let row = match title_line(lang, &ti) {
                            Some(line) => view! {
                                <ListRow title=name caption=line end=RowEnd::Chevron
                                    selected=Signal::derive(move || !phone && open.get().as_deref() == Some(id.as_str()))
                                    on_click=Callback::new(move |_| { save.set(SaveState::Idle); open.set(Some(id2.clone())) }) />
                            }.into_any(),
                            None => view! {
                                <ListRow title=name end=RowEnd::Chevron
                                    selected=Signal::derive(move || !phone && open.get().as_deref() == Some(id.as_str()))
                                    on_click=Callback::new(move |_| { save.set(SaveState::Idle); open.set(Some(id2.clone())) }) />
                            }.into_any(),
                        };
                        row
                    }).collect_view()}
                </ListCard>
            }
            .into_any(),
        }
    };

    // The editor is made again whenever another title opens, from that title's values.
    let editor = move || {
        let which = open.get()?;
        let title = match state.get() {
            TitlesState::Ready(list) => list.into_iter().find(|ti| ti.id == which),
            _ => None,
        };
        if which != NEW && title.is_none() {
            return None;
        }
        let cat = catalogue.get();
        Some(view! {
            <TitleEditor title=title catalogue=cat teams=teams save=save phone=phone on_save=on_save
                on_delete=on_delete on_close=Callback::new(move |_| open.set(None)) />
        })
    };

    let list_part = move || {
        view! {
            <section class="titles-list">
                {on_back.map(|cb| view! {
                    <nav class="auth-nav give-nav">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                    </nav>
                })}
                <div class="titles-head">
                    <h1 class="t-large-title">{tr("titles-title")}</h1>
                    <Button label=tr("titles-new") kind=ButtonKind::Secondary on_click=new_title />
                </div>
                {list}
            </section>
        }
    };

    view! {
        <div class="titles" class:titles-phone=phone>
            {move || if phone {
                match editor() {
                    Some(e) => e.into_any(),
                    None => list_part().into_any(),
                }
            } else {
                view! { {list_part()} <div class="titles-side">{editor}</div> }.into_any()
            }}
        </div>
    }
}

/// The debug page `#titles-<full|new|noname|saving|saved|failed|delete>`: Figma's six
/// titles, Media team open (34:4293 to 134:23122).
#[cfg(debug_assertions)]
#[component]
pub fn TitlesPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [ { "key": "media", "sort": 1, "name": { "en": "Media", "fr": "Médias", "ar": "الإعلام" } } ],
        "powers": [
            { "key": "pictures", "sort": 1, "per_event": true, "grp": "media", "name": { "en": "Pictures and tags", "fr": "Photos et tags", "ar": "الصور والوسوم" } },
            { "key": "club_posts", "sort": 2, "per_event": false, "grp": "media", "name": { "en": "Club page posts", "fr": "Publications de la page du club", "ar": "منشورات صفحة النادي" } },
            { "key": "workshops", "sort": 3, "per_event": true, "grp": "media", "name": { "en": "Workshops and applicants", "fr": "Ateliers et candidats", "ar": "الورشات والمترشحون" } },
            { "key": "people", "sort": 4, "per_event": false, "grp": "media", "name": { "en": "People and profile answers", "fr": "Personnes et réponses du profil", "ar": "الأشخاص وإجابات الملف" } }
        ]
    }))
    .unwrap();
    // More powers than the window holds, as the club has.
    let catalogue = if matches!(state.as_str(), "many" | "manynew") {
        let mut c = catalogue;
        let once = c.powers.clone();
        for n in 1..5 {
            c.powers.extend(once.iter().cloned().map(|mut p| {
                p.key = format!("{}{n}", p.key);
                p
            }));
        }
        c
    } else {
        catalogue
    };
    let list: Vec<TitleInfo> = serde_json::from_value(serde_json::json!([
        { "id": "t1", "builtin": "president", "name": "President", "all_powers": true, "protected": true, "holders": 1, "holder": "Yacine Ouali", "on_board": true },
        { "id": "t2", "builtin": "vice_president", "name": "Vice president", "holders": 1, "holder": "Mahdi Haddad", "on_board": true },
        { "id": "t3", "builtin": "head_of_logistics", "name": "Head of logistics", "holders": 1, "holder": "Ayoub Bensalem", "on_board": true },
        { "id": "t4", "builtin": "media_team", "name": "Media team", "holders": 3, "team": "media", "powers": [
            { "key": "pictures", "view": true, "edit": true }, { "key": "club_posts", "view": true, "edit": true },
            { "key": "workshops", "view": true, "edit": false } ] },
        { "id": "t5", "builtin": "mentor", "name": "Mentor", "holders": 6, "per_workshop": true },
        { "id": "t6", "builtin": "member", "name": "Member", "holders": 188, "protected": true }
    ]))
    .unwrap();
    let (which, save) = match state.as_str() {
        "new" | "noname" | "manynew" => (NEW, SaveState::Idle),
        "saving" => ("t4", SaveState::Saving),
        "saved" => ("t4", SaveState::Saved(6)),
        "failed" => ("t4", SaveState::Failed("D-500".into())),
        _ => ("t4", SaveState::Idle),
    };
    let state = StoredValue::new(state);
    let save = StoredValue::new(save);
    let list = StoredValue::new(list);
    let catalogue = StoredValue::new(catalogue);
    let teams: Vec<wameedh_supa::members::TeamName> = serde_json::from_value(serde_json::json!([
        { "id": "media", "builtin": "media", "name": "Media" },
        { "id": "projects", "builtin": "projects", "name": "Projects" },
        { "id": "logistics", "builtin": "logistics", "name": "Logistics" }
    ]))
    .unwrap();
    let teams = Signal::stored(teams);
    let screen = move |phone: bool| {
        let open = RwSignal::new(Some(which.to_string()));
        if phone && state.get_value() == "full" {
            open.set(None);
        }
        let sv = RwSignal::new(save.get_value());
        let v = view! {
            <Titles state=TitlesState::Ready(list.get_value()) catalogue=catalogue.get_value() teams=teams open=open save=sv
                phone=phone on_save=Callback::new(move |_| sv.set(SaveState::Saved(3)))
                on_delete=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        };
        // Press Save on the empty name, or Delete, as Figma shows it.
        let st = state.get_value();
        if st == "noname" || st == "delete" {
            request_animation_frame(move || {
                let doc = document();
                let sel = if st == "noname" {
                    ".titles-actions .btn-primary"
                } else {
                    ".titles-actions .btn-quiet"
                };
                if let Ok(Some(el)) = doc.query_selector(sel)
                    && let Ok(el) = wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(el)
                {
                    el.click();
                }
            });
        }
        v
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_says_who_holds_it() {
        let one: TitleInfo = serde_json::from_value(serde_json::json!(
            { "id": "a", "name": "Vice president", "holders": 1, "holder": "Mahdi Haddad" }))
        .unwrap();
        assert_eq!(title_line(Lang::En, &one).as_deref(), Some("Mahdi Haddad"));
        let none: TitleInfo =
            serde_json::from_value(serde_json::json!({ "id": "b", "name": "Teacher" })).unwrap();
        assert_eq!(title_line(Lang::En, &none), None, "nobody: no line");
    }
}
