//! P8.02 Inactive members (300:31187, phone 300:37452) and P8.03 Active again (300:35622,
//! phone 300:37701): who did nothing for a while, and who came back after their titles were
//! taken off. Nothing happens on its own (R138).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::inactive::{Again, Did, Held, Inactive, InactiveMembers, TakeOff};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, Select, SelectOption,
    Sheet, SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::{Avatar, comma, day, joined, offline_line};
use crate::screens::people::title_name;
use crate::screens::ticket_words::first_name;
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

pub type InactiveState = Load<InactiveMembers>;

/// A title in a window, with its tick.
type Ticked = (Held, RwSignal<bool>);

/// Someone in the window that takes titles off.
#[derive(Clone)]
pub struct Leaving {
    pub id: String,
    pub name: String,
    pub titles: Vec<Ticked>,
}

/// The green line, with what its Undo takes back.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub text: String,
    pub batch: Option<String>,
}

#[derive(Clone, Copy)]
pub struct InactiveLook {
    /// "inactive" or "again".
    pub tab: RwSignal<String>,
    pub picked: RwSignal<Vec<String>>,
    pub removing: RwSignal<bool>,
    pub leaving: RwSignal<Vec<Leaving>>,
    pub giving: RwSignal<bool>,
    pub back_to: RwSignal<Option<(Again, Vec<RwSignal<bool>>)>>,
    pub busy: RwSignal<bool>,
    pub said: RwSignal<Option<Said>>,
    /// The code of what didn't go.
    pub failed: RwSignal<Option<String>>,
    /// The months chosen, as the list writes them.
    pub after: RwSignal<String>,
}

impl InactiveLook {
    pub fn new() -> Self {
        Self {
            tab: RwSignal::new("inactive".into()),
            picked: RwSignal::new(Vec::new()),
            removing: RwSignal::new(false),
            leaving: RwSignal::new(Vec::new()),
            giving: RwSignal::new(false),
            back_to: RwSignal::new(None),
            busy: RwSignal::new(false),
            said: RwSignal::new(None),
            failed: RwSignal::new(None),
            after: RwSignal::new("6".into()),
        }
    }

    pub fn clear(&self) {
        self.tab.set("inactive".into());
        self.picked.set(Vec::new());
        self.removing.set(false);
        self.giving.set(false);
        self.said.set(None);
        self.failed.set(None);
    }

    /// Opens the window for those ticked, every title of theirs ticked.
    pub fn remove(&self, all: &InactiveMembers) {
        let on = self.picked.get_untracked();
        self.leaving.set(
            all.inactive
                .iter()
                .filter(|p| on.contains(&p.id))
                .map(|p| Leaving {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    titles: p
                        .titles
                        .iter()
                        .map(|x| (x.clone(), RwSignal::new(true)))
                        .collect(),
                })
                .collect(),
        );
        self.failed.set(None);
        self.removing.set(true);
    }

    pub fn give(&self, p: &Again) {
        let ticks = p.titles.iter().map(|_| RwSignal::new(true)).collect();
        self.back_to.set(Some((p.clone(), ticks)));
        self.failed.set(None);
        self.giving.set(true);
    }

    /// Whom to take what off; nobody left without a tick.
    pub fn taken(&self) -> Vec<TakeOff> {
        self.leaving.with(|l| {
            l.iter()
                .map(|p| TakeOff {
                    person: p.id.clone(),
                    titles: p
                        .titles
                        .iter()
                        .filter(|x| x.1.get())
                        .map(|x| x.0.id.clone())
                        .collect(),
                })
                .filter(|p| !p.titles.is_empty())
                .collect()
        })
    }

    pub fn given(&self) -> Vec<Held> {
        self.back_to.with(|b| {
            b.iter()
                .flat_map(|(p, on)| p.titles.iter().zip(on))
                .filter(|(_, on)| on.get())
                .map(|(x, _)| x.clone())
                .collect()
        })
    }
}

impl Default for InactiveLook {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub remove: Callback<()>,
    pub undo: Callback<String>,
    pub give: Callback<()>,
    pub after: Callback<String>,
    /// Send a notification to those ticked; none without its power.
    pub notify: Signal<Option<Callback<()>>>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

/// "Member, Media team".
fn names(lang: Lang, titles: &[Held]) -> String {
    titles
        .iter()
        .map(|x| title_name(lang, x.builtin.as_deref(), &x.name))
        .collect::<Vec<_>>()
        .join(comma(lang))
}

/// "Member and Media team", "Member, Events and Media team".
fn listed(lang: Lang, titles: &[Held]) -> String {
    match titles {
        [] => String::new(),
        [one] => names(lang, std::slice::from_ref(one)),
        [first @ .., last] => with(
            lang,
            "ina-and",
            &[
                ("a", names(lang, first)),
                ("b", names(lang, std::slice::from_ref(last))),
            ],
        ),
    }
}

/// "Titles removed for Karim and Selma."
pub fn removed(lang: Lang, people: &[String]) -> String {
    match people {
        [a] => with(lang, "ina-removed-one", &[("a", first_name(a))]),
        [a, b] => with(
            lang,
            "ina-removed-two",
            &[("a", first_name(a)), ("b", first_name(b))],
        ),
        _ => with_n(lang, "ina-removed-n", people.len()),
    }
}

/// "Selma is Member and Media team again."
pub fn given_back(lang: Lang, name: &str, titles: &[Held]) -> String {
    with(
        lang,
        "ina-given",
        &[("name", first_name(name)), ("titles", listed(lang, titles))],
    )
}

fn last_checked(lang: Lang, p: &Inactive, year: i32) -> String {
    match &p.checked {
        Some(d) => with(lang, "ina-checked", &[("day", day(lang, d, year))]),
        None => t(lang, "ina-never-checked", None),
    }
}

fn last_task(lang: Lang, p: &Inactive, year: i32) -> String {
    match &p.task {
        Some(d) => with(lang, "ina-task", &[("day", day(lang, d, year))]),
        None => t(lang, "ina-no-task", None),
    }
}

/// "Checked in Tue 8 Dec, Embedded Systems".
fn came_back(lang: Lang, p: &Again, year: i32) -> String {
    let key = match p.did {
        Did::CheckIn => "ina-did-checked",
        Did::HandedIn => "ina-did-handed",
        Did::TaskDone => "ina-did-task",
    };
    let did = with(lang, key, &[("day", day(lang, &p.day, year))]);
    joined(lang, &[Some(&did), p.place.as_deref()])
}

fn date(c: &Chosen, iso: Option<&str>) -> String {
    match iso {
        Some(d) if c.pdf => Day::parse(d).map_or_else(String::new, |d| d.format(c.lang)),
        Some(d) => d.to_string(),
        None => String::new(),
    }
}

fn inactive_table(c: &Chosen, rows: &[&Inactive]) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let columns: [Column<Inactive>; 4] = [
        ("people-col-name", 1.8, Name, &|p| p.name.clone()),
        ("ina-col-titles", 1.8, Plain, &|p| names(c.lang, &p.titles)),
        ("ina-col-checked", 1.2, Plain, &|p| {
            date(c, p.checked.as_deref())
        }),
        ("ina-col-task", 1.2, Plain, &|p| date(c, p.task.as_deref())),
    ];
    list_table(
        c,
        "ina-title",
        String::new(),
        "people-col-name",
        rows,
        &columns,
    )
}

fn again_table(c: &Chosen, rows: &[&Again]) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let columns: [Column<Again>; 5] = [
        ("people-col-name", 1.8, Name, &|p| p.name.clone()),
        ("ina-col-was", 1.8, Plain, &|p| names(c.lang, &p.titles)),
        ("ina-col-removed", 1.2, Plain, &|p| date(c, Some(&p.taken))),
        ("ina-col-back", 1.2, Plain, &|p| date(c, Some(&p.day))),
        ("ina-col-place", 1.6, Plain, &|p| {
            p.place.clone().unwrap_or_default()
        }),
    ];
    list_table(
        c,
        "ina-again",
        String::new(),
        "people-col-name",
        rows,
        &columns,
    )
}

const INACTIVE_PARTS: [&str; 3] = ["ina-col-titles", "ina-col-checked", "ina-col-task"];
const AGAIN_PARTS: [&str; 4] = [
    "ina-col-was",
    "ina-col-removed",
    "ina-col-back",
    "ina-col-place",
];

/// A title and its tick, in both windows.
fn tick(lang: Lang, x: &Held, on: RwSignal<bool>) -> impl IntoView + use<> {
    let name = title_name(lang, x.builtin.as_deref(), &x.name);
    view! {
        <div class="ina-tick">
            <Checkbox checked=on label=name.clone() />
            <span class="t-body" aria-hidden="true" on:click=move |_| on.update(|o| *o = !*o)>{name}</span>
        </div>
    }
}

#[component]
pub fn InactivePage(
    #[prop(into)] state: Signal<InactiveState>,
    look: InactiveLook,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    this_year: i32,
    acts: Acts,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let all = Memo::new(move |_| match state.get() {
        Load::Ready(l) => Some(l),
        _ => None,
    });
    let on_again = Memo::new(move |_| look.tab.with(|x| x == "again"));
    let inactive =
        Memo::new(move |_| all.with(|a| a.as_ref().map_or_else(Vec::new, |a| a.inactive.clone())));
    let again =
        Memo::new(move |_| all.with(|a| a.as_ref().map_or_else(Vec::new, |a| a.again.clone())));
    let may = Memo::new(move |_| all.with(|a| a.as_ref().is_some_and(|a| a.may)));
    let stopped = Signal::derive(move || offline.get() || look.busy.get());

    let tabs = Signal::derive(move || {
        let lang = ui.lang.get();
        [
            (
                "inactive",
                "ina-tab-inactive",
                "ina-tab-inactive-bare",
                inactive.with(Vec::len),
            ),
            ("again", "ina-tab-again", "ina-again", again.with(Vec::len)),
        ]
        .map(|(value, counted, bare, n)| ChoiceOption {
            value: value.into(),
            label: if all.with(Option::is_some) {
                with_n(lang, counted, n)
            } else {
                t(lang, bare, None)
            },
        })
        .to_vec()
    });
    let after = Signal::derive(move || {
        let lang = ui.lang.get();
        ["3", "6", "12"]
            .map(|m| SelectOption {
                value: m.into(),
                label: t(lang, &format!("ina-after-{m}"), None),
            })
            .to_vec()
    });

    let person = move |lang: Lang, p: Inactive| {
        let on = RwSignal::new(look.picked.with_untracked(|l| l.contains(&p.id)));
        let id = StoredValue::new(p.id.clone());
        Effect::new(move |_| {
            let on = on.get();
            let id = id.get_value();
            if look.picked.with_untracked(|l| l.contains(&id)) != on {
                look.picked.update(|l| {
                    if on {
                        l.push(id);
                    } else {
                        l.retain(|x| *x != id);
                    }
                });
            }
        });
        view! {
            <li class="ina-person">
                {may.get().then(|| view! { <Checkbox checked=on label=p.name.clone() disabled=!p.may /> })}
                <Avatar name=p.name.clone() />
                <div class="ina-text">
                    <span class="ina-name t-body-strong" dir="auto"><PersonName id=p.id.clone() name=p.name.clone() /></span>
                    <span class="t-caption">{names(lang, &p.titles)}</span>
                    <span class="t-caption">{last_checked(lang, &p, this_year)}</span>
                    <span class="t-caption">{last_task(lang, &p, this_year)}</span>
                </div>
            </li>
        }
    };
    let back = move |lang: Lang, p: Again| {
        let was = with(
            lang,
            "ina-was",
            &[
                ("titles", names(lang, &p.titles)),
                ("day", day(lang, &p.taken, this_year)),
            ],
        );
        let gives = p.may;
        let text = view! {
            <Avatar name=p.name.clone() />
            <span class="ina-text">
                <span class="ina-name t-body-strong" dir="auto"><PersonName id=p.id.clone() name=p.name.clone() /></span>
                <span class="t-caption">{came_back(lang, &p, this_year)}</span>
                <span class="t-caption">{was}</span>
            </span>
        };
        let p = StoredValue::new(p);
        let open = Callback::new(move |()| p.with_value(|p| look.give(p)));
        // On a phone the row itself opens the window (300:37740).
        if phone && gives {
            view! {
                <li class="ina-back">
                    <button type="button" class="ina-person ina-open" disabled=stopped on:click=move |_| open.run(())>{text}</button>
                </li>
            }
            .into_any()
        } else {
            view! {
                <li class="ina-person ina-back">
                    {text}
                    {gives.then(|| view! { <Button label=tr("ina-give") kind=ButtonKind::Secondary disabled=stopped on_click=open /> })}
                </li>
            }
            .into_any()
        }
    };
    let list = move || {
        let lang = ui.lang.get();
        if let Load::Error(code) = state.get() {
            return load_error(lang, "ina-error", code, acts.retry);
        }
        if all.with(Option::is_none) {
            return view! { <div aria-busy="true">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any();
        }
        if on_again.get() {
            let l = again.get();
            if l.is_empty() {
                return view! { <StateBlock icon=Icon::Me title=tr("ina-again-none") body=tr("ina-again-none-body") /> }.into_any();
            }
            let rows = l.into_iter().map(|p| back(lang, p)).collect_view();
            return view! { <ul class="ina-list">{rows}</ul> }.into_any();
        }
        let l = inactive.get();
        if l.is_empty() {
            let months = all.with(|a| a.as_ref().map_or(6, |a| a.months));
            let body = t(lang, &format!("ina-none-{months}"), None);
            return view! { <StateBlock icon=Icon::Me title=tr("ina-none") body=body /> }
                .into_any();
        }
        let rows = l.into_iter().map(|p| person(lang, p)).collect_view();
        view! { <ul class="ina-list">{rows}</ul> }.into_any()
    };
    // Above the list: how long it takes, and whose list the other one is.
    let rule = move || {
        if on_again.get() {
            return (!phone).then(|| {
                view! { <p class="ina-lead t-body">{tr("ina-again-lead")}</p> }.into_any()
            });
        }
        let after_how_long = move || {
            let months = all.with(|a| a.as_ref().map_or(6, |a| a.months));
            t(ui.lang.get(), &format!("ina-rule-{months}"), None)
        };
        if phone {
            // While choosing, the list has the room (300:37526).
            return (look.picked.with(Vec::is_empty) && !inactive.with(Vec::is_empty))
                .then(|| view! { <p class="ina-lead t-caption">{after_how_long}</p> }.into_any());
        }
        Some(
            view! {
                <div class="ina-rule">
                    <p class="ina-lead t-body">{after_how_long}</p>
                    <Select label=tr("ina-after") options=after value=look.after on_pick=acts.after
                        disabled=Signal::derive(move || stopped.get() || !may.get()) />
                </div>
            }
            .into_any(),
        )
    };
    let message = move || {
        let lang = ui.lang.get();
        if let Some(code) = look.failed.get() {
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{with(lang, "ina-failed", &[("code", code)])}</span>
                    </p>
                }
                .into_any(),
            );
        }
        let said = look.said.get()?;
        let undo = said.batch.map(|b| {
            view! {
                " "
                <button type="button" class="link-button" disabled=stopped
                    on:click=move |_| acts.undo.run(b.clone())>{tr("past-undo")}</button>
            }
        });
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{said.text}{undo}</span>
                </p>
            }
            .into_any(),
        )
    };
    let some = Memo::new(move |_| {
        !on_again.get() && all.with(Option::is_some) && look.picked.with(|l| !l.is_empty())
    });
    let remove = move || {
        view! {
            <Button label=tr("ina-remove") kind=if phone { ButtonKind::Destructive } else { ButtonKind::Secondary }
                disabled=stopped on_click=Callback::new(move |()| all.with_untracked(|a| if let Some(a) = a { look.remove(a) })) />
        }
    };
    let bar = move || {
        some.get().then(|| {
            if phone {
                return view! { <div class="ct-form-bar">{remove()}</div> }.into_any();
            }
            view! {
                <div class="ina-bar">
                    <span class="t-label">{move || with_n(ui.lang.get(), "hi-n-selected", look.picked.with(Vec::len))}</span>
                    {move || acts.notify.get().map(|go| view! {
                        <Button label=tr("notify-title") kind=ButtonKind::Quiet disabled=stopped on_click=go />
                    })}
                    {remove()}
                </div>
            }
            .into_any()
        })
    };

    // R138: each person's titles, and where they end up.
    let remove_title = Signal::derive(move || {
        let lang = ui.lang.get();
        look.leaving.with(|l| match l.as_slice() {
            [p] => with(lang, "ina-remove-one", &[("name", first_name(&p.name))]),
            _ => with_n(lang, "ina-remove-n", l.len()),
        })
    });
    let leaving = move || {
        let lang = ui.lang.get();
        look.leaving
            .get()
            .into_iter()
            .map(|p| {
                let ticks = p
                    .titles
                    .iter()
                    .map(|(x, on)| tick(lang, x, *on))
                    .collect_view();
                let titles = StoredValue::new(p.titles);
                let after = move || {
                    let stay: Vec<Held> = titles.with_value(|l| {
                        l.iter()
                            .filter(|x| !x.1.get())
                            .map(|x| x.0.clone())
                            .collect()
                    });
                    if stay.is_empty() {
                        t(lang, "ina-then-none", None)
                    } else {
                        with(lang, "ina-then", &[("titles", names(lang, &stay))])
                    }
                };
                view! {
                    <div class="ina-leaves" role="group" aria-label=p.name.clone()>
                        <h3 class="t-label" dir="auto">{p.name.clone()}</h3>
                        {ticks}
                        <p class="t-caption" aria-live="polite">{after}</p>
                    </div>
                }
            })
            .collect_view()
    };
    let give_title = Signal::derive(move || {
        let name = look
            .back_to
            .with(|b| b.as_ref().map(|b| first_name(&b.0.name)))
            .unwrap_or_default();
        with(ui.lang.get(), "ina-give-to", &[("name", name)])
    });
    let coming = move || {
        let lang = ui.lang.get();
        let (p, on) = look.back_to.get()?;
        Some(
            p.titles
                .iter()
                .zip(on)
                .map(|(x, on)| tick(lang, x, on))
                .collect_view(),
        )
    };
    let windows = view! {
        <Sheet open=look.removing title=remove_title body=tr("ina-remove-body") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.removing.set(false)) />
                <Button label=tr("ina-remove-do") kind=ButtonKind::Destructive busy=look.busy
                    disabled=Signal::derive(move || offline.get() || look.taken().is_empty()) on_click=acts.remove />
            }.into_any())>
            {leaving}
        </Sheet>
        <Sheet open=look.giving title=give_title form=true wide=true
            actions=Box::new(move || view! {
                <span class="ct-add-cancel">
                    <Button label=tr("ina-not-now") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.giving.set(false)) />
                </span>
                <div class="ct-wide-action ct-add-go">
                    <Button label=tr("ina-give-do") busy=look.busy
                        disabled=Signal::derive(move || offline.get() || look.given().is_empty()) on_click=acts.give />
                </div>
            }.into_any())>
            {coming}
            <Show when=move || !phone><p class="ina-note t-caption">{tr("ina-powers-too")}</p></Show>
        </Sheet>
    };

    let out = ExportForm::new("inactive", &INACTIVE_PARTS);
    let out_again = ExportForm::new("active-again", &AGAIN_PARTS);
    let exports = (!phone).then(|| {
        view! {
            {export_list(out, inactive.into(), "xp-people",
                move |lang, p: &Inactive| ExportRow { id: p.id.clone(), title: p.name.clone(), line: names(lang, &p.titles) }, inactive_table)}
            {export_list(out_again, again.into(), "xp-people",
                move |lang, p: &Again| ExportRow { id: p.id.clone(), title: p.name.clone(), line: names(lang, &p.titles) }, again_table)}
        }
    });
    let nothing = Signal::derive(move || {
        if on_again.get() {
            again.with(Vec::is_empty)
        } else {
            inactive.with(Vec::is_empty)
        }
    });
    let offline_note = move || {
        (offline.get() && all.with(Option::is_some))
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let title = move || {
        let key = if phone && on_again.get() {
            "ina-again"
        } else {
            "ina-title"
        };
        t(ui.lang.get(), key, None)
    };
    let choose = view! { <div class="choice-bare"><ChoiceGroup label=tr("ina-title") options=tabs value=look.tab /></div> };
    let page = view! {
        {choose}
        {offline_note}
        {message}
        {rule}
        {list}
    };
    let go_back = view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /> };
    if phone {
        return view! {
            <div class="ct ct-phone ina">
                <div class="auth-nav give-nav ct-nav">{go_back}</div>
                <div class="ct-page">
                    <h1 class="t-large-title">{title}</h1>
                    {page}
                </div>
                {bar}
            </div>
            {windows}
        }
        .into_any();
    }
    view! {
        <div class="ina ina-pc pc-page">
            <nav class="auth-nav give-nav">{go_back}</nav>
            <div class="cs-head">
                <h1 class="t-large-title">{title}</h1>
                <Button label=tr("cc-export") kind=ButtonKind::Quiet disabled=nothing
                    on_click=Callback::new(move |()| if on_again.get_untracked() { out_again.start(String::new()) } else { out.start(String::new()) }) />
            </div>
            {page}
            {bar}
        </div>
        {windows}
        {exports}
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(name: &str, builtin: Option<&str>) -> Held {
        Held {
            id: name.into(),
            name: name.into(),
            builtin: builtin.map(Into::into),
        }
    }

    #[test]
    fn what_was_done_is_said() {
        let en = Lang::En;
        let both = [held("Member", Some("member")), held("Robotics", None)];
        assert_eq!(
            given_back(en, "Selma Hamdi", &both).replace(['\u{2068}', '\u{2069}'], ""),
            "Selma is Member and Robotics again."
        );
        let two = ["Karim Bouzid".to_string(), "Selma Hamdi".to_string()];
        assert_eq!(
            removed(en, &two).replace(['\u{2068}', '\u{2069}'], ""),
            "Titles removed for Karim and Selma."
        );
    }

    #[test]
    fn nobody_without_a_tick_is_sent() {
        let owner = Owner::new();
        owner.set();
        let look = InactiveLook::new();
        look.picked.set(vec!["a".into(), "b".into()]);
        let person = |id: &str| Inactive {
            id: id.into(),
            titles: vec![held("Member", Some("member")), held("Robotics", None)],
            ..Inactive::default()
        };
        look.remove(&InactiveMembers {
            inactive: vec![person("a"), person("b"), person("c")],
            ..InactiveMembers::default()
        });
        look.leaving.with_untracked(|l| {
            l[0].titles[0].1.set(false);
            l[1].titles.iter().for_each(|x| x.1.set(false));
        });
        assert_eq!(
            look.taken(),
            [TakeOff {
                person: "a".into(),
                titles: vec!["Robotics".into()]
            }]
        );
    }
}
