//! P8.06 Making and sending a year's recaps, and P8.11 the list of its templates, from People:
//! who gets which one, the day they go out, how long they show, and one person's as they see it.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::recap::{Recap, RecapAdmin, Template};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd, Select,
    SelectOption, Sheet, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::comma;
use crate::screens::people::title_name;
use crate::screens::recap_story::{Story, StoryPictures};
use crate::screens::recap_words::years;
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::ticket_words::first_name;
use crate::shared::load::{Load, load_error};

pub type AdminState = Load<RecapAdmin>;

#[derive(Clone, Copy)]
pub struct AdminLook {
    /// The templates' own list instead of the page.
    pub templates: RwSignal<bool>,
    pub year: RwSignal<String>,
    pub send_day: RwSignal<String>,
    pub send_time: RwSignal<String>,
    /// "ever" or "days".
    pub visible: RwSignal<String>,
    pub from: RwSignal<String>,
    pub until: RwSignal<String>,
    /// Whose recap is shown beside, and theirs.
    pub person: RwSignal<String>,
    pub theirs: RwSignal<Load<Recap>>,
    pub step: RwSignal<usize>,
    pub busy: RwSignal<bool>,
    /// What didn't work: its words and its code.
    pub failed: RwSignal<Option<(&'static str, String)>>,
    pub adding: RwSignal<bool>,
    pub tried: RwSignal<bool>,
    pub name: RwSignal<String>,
    /// "batch", "title" or "people".
    pub who: RwSignal<String>,
    pub batch: RwSignal<String>,
    pub title: RwSignal<String>,
    /// Joined by `MANY_SEP`.
    pub people: RwSignal<String>,
    pub start: RwSignal<String>,
    /// The template whose removal is asked about.
    pub removing: RwSignal<Option<Template>>,
}

impl AdminLook {
    pub fn new() -> Self {
        let empty = || RwSignal::new(String::new());
        Self {
            templates: RwSignal::new(false),
            year: empty(),
            send_day: empty(),
            send_time: empty(),
            visible: RwSignal::new("ever".into()),
            from: empty(),
            until: empty(),
            person: empty(),
            theirs: RwSignal::new(Load::Loading),
            step: RwSignal::new(0),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            adding: RwSignal::new(false),
            tried: RwSignal::new(false),
            name: empty(),
            who: RwSignal::new("batch".into()),
            batch: empty(),
            title: empty(),
            people: empty(),
            start: empty(),
            removing: RwSignal::new(None),
        }
    }

    /// What is saved, in the fields.
    pub fn fill(&self, a: &RecapAdmin) {
        self.year.set(a.year.to_string());
        let (day, time) = a
            .send_on
            .as_deref()
            .and_then(|s| s.split_once('T'))
            .unwrap_or_default();
        self.send_day.set(day.into());
        self.send_time.set(time.chars().take(5).collect());
        let days = a.from.is_some();
        self.visible.set(if days { "days" } else { "ever" }.into());
        self.from.set(a.from.clone().unwrap_or_default());
        self.until.set(a.until.clone().unwrap_or_default());
    }

    pub fn add(&self, a: &RecapAdmin) {
        self.tried.set(false);
        self.name.set(String::new());
        self.who.set("batch".into());
        self.batch.set(
            a.batches
                .first()
                .map(|b| b.batch.to_string())
                .unwrap_or_default(),
        );
        self.title.set(String::new());
        self.people.set(String::new());
        self.start.set(
            a.templates
                .iter()
                .find(|t| t.who == "rest")
                .map(|t| t.id.clone())
                .unwrap_or_default(),
        );
        self.adding.set(true);
    }

    /// Whether the new template has a name and somebody.
    pub fn complete(&self) -> bool {
        let whom = match self.who.get_untracked().as_str() {
            "batch" => self.batch,
            "title" => self.title,
            _ => self.people,
        };
        !self.name.with_untracked(|n| n.trim().is_empty()) && !whom.with_untracked(String::is_empty)
    }
}

impl Default for AdminLook {
    fn default() -> Self {
        Self::new()
    }
}

/// What the page asks for; its section answers.
#[derive(Clone, Copy)]
pub struct AdminActs {
    pub prepare: Callback<()>,
    pub again: Callback<()>,
    pub send: Callback<()>,
    pub add: Callback<()>,
    pub order: Callback<Vec<String>>,
    pub remove: Callback<String>,
    /// Opens a template's screens, or one person's.
    pub template: Callback<String>,
    pub edit: Callback<String>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

fn people(lang: Lang, n: u32) -> String {
    with_n(lang, "tkt-people-n", n as usize)
}

pub fn template_name(lang: Lang, x: &Template) -> String {
    x.name.clone().unwrap_or_else(|| t(lang, "rca-rest", None))
}

/// "Batch 2026, 86 people"; `whole` names the title too: "Title Media, 14 people".
pub fn whom(lang: Lang, x: &Template, whole: bool) -> String {
    let what = match x.who.as_str() {
        "batch" => with(
            lang,
            "rca-batch",
            &[("year", x.batch.unwrap_or_default().to_string())],
        ),
        "title" if whole => {
            let n = x.title_name.clone().unwrap_or_default();
            with(
                lang,
                "rca-title",
                &[("title", title_name(lang, x.title_builtin.as_deref(), &n))],
            )
        }
        "title" => t(lang, "rca-by-title", None),
        "people" => t(lang, "rca-chosen", None),
        _ => t(lang, "rca-anyone", None),
    };
    format!("{what}{}{}", comma(lang), people(lang, x.people))
}

/// "Today, 10:40", or "Mon 21 Jun".
fn changed(lang: Lang, at: &str, today: Day) -> String {
    let (day, time) = at.split_once('T').unwrap_or((at, ""));
    match Day::parse(day) {
        Some(d) if d == today => format!(
            "{}{}{}",
            t(lang, "rca-today", None),
            comma(lang),
            time.chars().take(5).collect::<String>()
        ),
        Some(d) => d.short_with_weekday(lang),
        None => String::new(),
    }
}

/// "Mon 28 Jun, 10:00"; empty before a day is chosen.
pub fn when(lang: Lang, day: &str, time: &str) -> String {
    match Day::parse(day) {
        Some(d) if time.is_empty() => d.short_with_weekday(lang),
        Some(d) => format!("{}{}{time}", d.short_with_weekday(lang), comma(lang)),
        None => String::new(),
    }
}

/// The order after row `from` was dropped in gap `to`: everyone else stays the last.
fn ordered(all: &[Template], from: usize, to: usize) -> Option<Vec<String>> {
    let ids: Vec<String> = all
        .iter()
        .filter(|x| x.who != "rest")
        .map(|x| x.id.clone())
        .collect();
    let n = ids.len();
    moved(ids, from, to.min(n))
}

#[component]
pub fn RecapAdminPage(
    #[prop(into)] state: Signal<AdminState>,
    look: AdminLook,
    acts: AdminActs,
    pictures: StoryPictures,
    #[prop(into)] offline: Signal<bool>,
    today: Day,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let admin = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) => Some(a.clone()),
            _ => None,
        })
    });
    let of = move |f: fn(&RecapAdmin) -> bool| admin.with(|a| a.as_ref().is_some_and(f));
    let may = Memo::new(move |_| of(|a| a.may));
    let stage =
        Memo::new(move |_| admin.with(|a| a.as_ref().map(|a| a.state.clone()).unwrap_or_default()));
    let stopped = Signal::derive(move || look.busy.get() || offline.get());
    let locked = Signal::derive(move || !may.get() || offline.get());
    let templates = Memo::new(move |_| {
        admin.with(|a| a.as_ref().map(|a| a.templates.clone()).unwrap_or_default())
    });

    // What was done, what is ready, or what didn't work ----------------------
    let banner = move || {
        let lang = ui.lang.get();
        let wrong = |text: String| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{text}</span>
                </p>
            }
            .into_any()
        };
        if let Some((key, code)) = look.failed.get() {
            return Some(wrong(with(lang, key, &[("code", code)])));
        }
        let a = admin.get()?;
        let said = match a.state.as_str() {
            _ if a.failed => {
                return Some(wrong(with(
                    lang,
                    "rca-not-sent",
                    &[("code", "N-500".into())],
                )));
            }
            "ready" => {
                let n = with_n(lang, "rca-ready", a.total as usize);
                let on = when(lang, &look.send_day.get(), &look.send_time.get());
                if on.is_empty() {
                    n
                } else {
                    format!("{n} {}", with(lang, "rca-go-out", &[("day", on)]))
                }
            }
            "sent" => with_n(lang, "rca-sent", a.sent_to.unwrap_or_default() as usize),
            _ => return None,
        };
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{said}</span>
                </p>
            }
            .into_any(),
        )
    };

    // The page ---------------------------------------------------------------
    let year_options = Signal::derive(move || {
        admin.with(|a| {
            a.iter()
                .flat_map(|a| &a.years)
                .map(|y| SelectOption {
                    value: y.to_string(),
                    label: years(*y),
                })
                .collect::<Vec<_>>()
        })
    });
    let rows = move || {
        let lang = ui.lang.get();
        let rows = templates
            .get()
            .into_iter()
            .map(|x| {
                let id = x.id.clone();
                view! {
                    <ListRow title=template_name(lang, &x) caption=whom(lang, &x, false) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| acts.template.run(id.clone())) />
                }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard> }
    };
    let open_add = Callback::new(move |()| {
        if let Some(a) = admin.get_untracked() {
            look.add(&a);
        }
    });
    let (send_open, from_open, until_open) = (
        RwSignal::new(false),
        RwSignal::new(false),
        RwSignal::new(false),
    );
    let (date, unused) = (RwSignal::new("date"), RwSignal::new(String::new()));
    let send_shown = Signal::derive(move || {
        let said = when(ui.lang.get(), &look.send_day.get(), &look.send_time.get());
        if said.is_empty() {
            t(ui.lang.get(), "rca-no-day", None)
        } else {
            said
        }
    });
    let one_day =
        move |v: RwSignal<String>| Signal::derive(move || when(ui.lang.get(), &v.get(), ""));
    let visible = Signal::derive(move || {
        ["ever", "days"]
            .map(|v| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), &format!("rca-{v}"), None),
            })
            .to_vec()
    });
    let making = move || {
        let a = admin.get().filter(|a| a.state == "preparing")?;
        let lang = ui.lang.get();
        let line = with(
            lang,
            "rca-making",
            &[
                ("n", with_n(lang, "rca-recaps", a.total as usize)),
                ("done", a.done.to_string()),
            ],
        );
        let part = 100.0 * f64::from(a.done) / f64::from(a.total.max(1));
        Some(view! {
            <div class="rca-making" role="status">
                <p class="t-body">{line}</p>
                <span class="rca-bar" aria-hidden="true"><span style=format!("inline-size: {part:.1}%")></span></span>
            </div>
        })
    };
    let buttons = move || {
        if !may.get() {
            return None;
        }
        Some(match stage.get().as_str() {
            "ready" => {
                // Tried and not sent: sending again is the one thing to do.
                let kind = if of(|a| a.failed) {
                    ButtonKind::Primary
                } else {
                    ButtonKind::Secondary
                };
                view! {
                    <Button label=tr("rca-send") kind=kind busy=look.busy disabled=offline on_click=acts.send />
                    <Button label=tr("rca-again") kind=ButtonKind::Quiet disabled=stopped on_click=acts.again />
                }
                .into_any()
            }
            "sent" => ().into_any(),
            _ => view! {
                <Button label=tr("rca-prepare") disabled=offline on_click=acts.prepare
                    busy=Signal::derive(move || look.busy.get() || stage.get() == "preparing") />
            }
            .into_any(),
        })
    };
    let left = move || {
        view! {
            <Select label=tr("rca-year") options=year_options value=look.year disabled=look.busy />
            <div class="rca-part">
                <h2 class="field-label t-label">{tr("rca-templates")}</h2>
                {rows}
                <div class="rca-row">
                    {move || may.get().then(|| view! {
                        <Button label=tr("rca-add") kind=ButtonKind::Quiet disabled=stopped on_click=open_add />
                    })}
                    <Button label=tr("rca-list") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.templates.set(true)) />
                </div>
            </div>
            <PickBox label=tr("rca-send-on") shown=send_shown
                disabled=Signal::derive(move || locked.get() || stage.get() == "sent")
                on_click=Callback::new(move |()| send_open.set(true)) />
            {move || {
                // A choice can't be stopped, only not offered.
                if may.get() {
                    view! { <ChoiceGroup label=tr("rca-visible") options=visible value=look.visible /> }.into_any()
                } else {
                    view! { <ChoiceGroup label=tr("rca-visible") options=visible value=look.visible locked=true /> }.into_any()
                }
            }}
            <Show when=move || look.visible.with(|v| v == "days")>
                <div class="rca-days">
                    <PickBox label=tr("rca-from") shown=one_day(look.from) disabled=locked on_click=Callback::new(move |()| from_open.set(true)) />
                    <PickBox label=tr("rca-until") shown=one_day(look.until) disabled=locked on_click=Callback::new(move |()| until_open.set(true)) />
                </div>
            </Show>
            {making}
            <div class="rca-row">{buttons}</div>
        }
    };
    let folk = Signal::derive(move || {
        admin.with(|a| {
            a.iter()
                .flat_map(|a| &a.folk)
                .map(|p| SelectOption {
                    value: p.id.clone(),
                    label: p.name.clone(),
                })
                .collect::<Vec<_>>()
        })
    });
    let theirs = Memo::new(move |_| {
        look.theirs.with(|r| match r {
            Load::Ready(r) => Some(r.clone()),
            _ => None,
        })
    });
    let shows = Memo::new(move |_| theirs.with(|r| r.as_ref().is_some_and(|r| !r.nothing)));
    let beside = move || {
        let who = Signal::derive(move || {
            let lang = ui.lang.get();
            theirs.with(|r| {
                r.as_ref().map(|r| {
                    let n = first_name(&r.name);
                    with(
                        lang,
                        "rca-edit",
                        &[
                            ("name", n.clone()),
                            ("of", crate::screens::logistics_words::of(lang, &n)),
                        ],
                    )
                })
            })
        });
        let other = move || {
            look.theirs.with(|r| match r {
                Load::Ready(r) if r.nothing => {
                    let name = first_name(&r.name);
                    let (a, b) = (name.clone(), name);
                    view! {
                        <StateBlock icon=Icon::Certificate
                            title=Signal::derive(move || with(ui.lang.get(), "rca-nothing", &[("name", a.clone())]))
                            body=Signal::derive(move || with(ui.lang.get(), "rca-nothing-body", &[("name", b.clone())])) />
                    }
                    .into_any()
                }
                Load::Error(code) => load_error(ui.lang.get(), "rca-theirs-not-loaded", code.clone(), acts.retry).into_any(),
                _ => view! { <div class="rca-card sk" aria-hidden="true"></div> }.into_any(),
            })
        };
        view! {
            <Select label=tr("rca-preview") options=folk value=look.person search=tr("rca-find") />
            {move || (may.get() && shows.get()).then(|| view! {
                <div class="rca-edit">
                    <Button label=Signal::derive(move || who.get().unwrap_or_default()) kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |()| acts.edit.run(look.person.get_untracked())) />
                </div>
            })}
            <Show when=move || shows.get() fallback=other>
                <div class="rca-card">
                    <div class="rca-small">
                        <Story recap=Signal::derive(move || theirs.get().unwrap_or_default()) step=look.step pictures=pictures />
                    </div>
                </div>
            </Show>
        }
    };

    // The templates' own list ------------------------------------------------
    let table = move || {
        let lang = ui.lang.get();
        let all = templates.get();
        let line = |x: &Template| {
            [
                whom(lang, x, true),
                x.screens.len().to_string(),
                changed(lang, &x.changed, today),
            ]
        };
        let rows: Vec<ReorderRow> = all
            .iter()
            .map(|x| ReorderRow {
                key: x.id.clone(),
                label: template_name(lang, x),
                caption: if phone {
                    let [a, _, c] = line(x);
                    let n = with_n(lang, "rca-screens-n", x.screens.len());
                    [a, n, c].join(comma(lang))
                } else {
                    String::new()
                },
                lock: false,
            })
            .collect();
        let cells = all
            .iter()
            .map(|x| if phone { Vec::new() } else { line(x).to_vec() })
            .collect::<Vec<_>>();
        let list = StoredValue::new(all);
        let on_move = Callback::new(move |(from, to): (usize, usize)| {
            if let Some(ids) = list.with_value(|l| ordered(l, from, to))
                && may.get_untracked()
                && !stopped.get_untracked()
            {
                acts.order.run(ids);
            }
        });
        let more = Callback::new(move |i: usize| {
            let x = list
                .with_value(|l| l.get(i).cloned())
                .filter(|x| x.who != "rest");
            match x {
                Some(x) if may.get_untracked() => {
                    let label = with(
                        ui.lang.get_untracked(),
                        "rca-remove",
                        &[("name", template_name(lang, &x))],
                    );
                    view! {
                        <IconButton icon=Icon::Close label=label disabled=stopped
                            on_click=Callback::new(move |()| look.removing.set(Some(x.clone()))) />
                    }
                    .into_any()
                }
                _ => ().into_any(),
            }
        });
        view! {
            <p class="t-body rca-lead">{tr("rca-order")}</p>
            {(!phone).then(|| view! {
                <div class="rca-table-head t-label-regular" aria-hidden="true">
                    <span>{tr("rca-template")}</span><span>{tr("rca-who")}</span><span>{tr("rca-screens")}</span><span>{tr("rca-changed")}</span>
                </div>
            })}
            <ReorderList rows=rows cells=cells on_move=on_move on_open=acts.template more=more />
        }
    };
    let add_button = move || {
        may.get()
            .then(|| view! { <Button label=tr("rca-add") disabled=stopped on_click=open_add /> })
    };
    let back = Callback::new(move |()| {
        if look.templates.get_untracked() {
            look.templates.set(false);
        } else {
            acts.back.run(());
        }
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if look.templates.get() {
            let y = admin
                .with(|a| a.as_ref().map(|a| a.year))
                .unwrap_or_default();
            with(lang, "rca-templates-of", &[("years", years(y))])
        } else {
            t(lang, "rca-heading", None)
        }
    });

    // The windows ------------------------------------------------------------
    let missing = move |v: RwSignal<String>, key: &'static str| {
        Signal::derive(move || {
            (look.tried.get() && v.with(|v| v.trim().is_empty()))
                .then(|| t(ui.lang.get(), key, None))
        })
    };
    let kinds = Signal::derive(move || {
        ["batch", "title", "people"]
            .map(|v| SelectOption {
                value: v.into(),
                label: t(ui.lang.get(), &format!("rca-a-{v}"), None),
            })
            .to_vec()
    });
    let batches = Signal::derive(move || {
        let lang = ui.lang.get();
        admin.with(|a| {
            a.iter()
                .flat_map(|a| &a.batches)
                .map(|b| SelectOption {
                    value: b.batch.to_string(),
                    label: format!("{}{}{}", b.batch, comma(lang), people(lang, b.people)),
                })
                .collect::<Vec<_>>()
        })
    });
    let titles = Signal::derive(move || {
        let lang = ui.lang.get();
        admin.with(|a| {
            a.iter()
                .flat_map(|a| &a.titles)
                .map(|x| SelectOption {
                    value: x.id.clone(),
                    label: format!(
                        "{}{}{}",
                        title_name(lang, x.builtin.as_deref(), &x.name),
                        comma(lang),
                        people(lang, x.people)
                    ),
                })
                .collect::<Vec<_>>()
        })
    });
    let starts = Signal::derive(move || {
        let lang = ui.lang.get();
        templates.with(|l| {
            l.iter()
                .map(|x| SelectOption {
                    value: x.id.clone(),
                    label: template_name(lang, x),
                })
                .collect::<Vec<_>>()
        })
    });
    let which = move || {
        match look.who.get().as_str() {
        "batch" => view! { <Select label=tr("rca-which-batch") options=batches value=look.batch error=missing(look.batch, "rca-pick") /> }.into_any(),
        "title" => view! { <Select label=tr("rca-which-title") options=titles value=look.title error=missing(look.title, "rca-pick") /> }.into_any(),
        _ => view! {
            <Select label=tr("rca-which-people") options=folk value=look.people many=true search=tr("rca-find") error=missing(look.people, "rca-pick") />
        }.into_any(),
    }
    };
    let removing_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let name = look
            .removing
            .with(|x| x.as_ref().map(|x| template_name(lang, x)));
        with(
            lang,
            "rca-remove-ask",
            &[("name", name.unwrap_or_default())],
        )
    });
    let remove_open = RwSignal::new(false);
    Effect::new(move |_| remove_open.set(look.removing.with(Option::is_some)));
    Effect::new(move |_| {
        if !remove_open.get() && look.removing.with_untracked(Option::is_some) {
            look.removing.set(None);
        }
    });
    let windows = view! {
        <DateTimeSheet open=send_open day=look.send_day starts=look.send_time ends=unused
            marked=Signal::stored(Vec::new()) focus=date single=true />
        <DateTimeSheet open=from_open day=look.from starts=unused ends=unused
            marked=Signal::stored(Vec::new()) focus=date day_only=true />
        <DateTimeSheet open=until_open day=look.until starts=unused ends=unused
            marked=Signal::stored(Vec::new()) focus=date day_only=true />
        <Sheet open=look.adding title=tr("rca-add") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("rca-cancel") kind=ButtonKind::Quiet disabled=look.busy on_click=Callback::new(move |()| look.adding.set(false)) />
                <Button label=tr("rca-add-it") busy=look.busy disabled=offline on_click=acts.add />
            }.into_any())>
            <TextField label=tr("rca-name") value=look.name error=missing(look.name, "rca-no-name") />
            <Select label=tr("rca-who") options=kinds value=look.who />
            {which}
            <Select label=tr("rca-start") options=starts value=look.start />
        </Sheet>
        <Sheet open=remove_open title=removing_title body=tr("rca-remove-body") confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("rca-remove-it") kind=ButtonKind::Destructive busy=look.busy on_click=Callback::new(move |()| {
                    if let Some(x) = look.removing.get_untracked() { acts.remove.run(x.id); }
                }) />
                <Button label=tr("rca-cancel") kind=ButtonKind::Quiet disabled=look.busy on_click=Callback::new(move |()| remove_open.set(false)) />
            }.into_any()) />
    };

    let body = move || {
        let part = state.with(|s| match s {
            Load::Loading => 0,
            Load::Error(_) => 1,
            Load::Ready(_) => 2,
        });
        match part {
            0 => view! { <ListCard>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard> }.into_any(),
            1 => {
                let code = state.with(|s| match s {
                    Load::Error(c) => c.clone(),
                    _ => String::new(),
                });
                load_error(ui.lang.get(), "rca-not-loaded", code, acts.retry).into_any()
            }
            _ if look.templates.get() => view! { <div class="rca-list">{banner}{table}</div> }.into_any(),
            _ => view! {
                <div class="rca-two">
                    <div class="rca-left">{banner}{left()}</div>
                    <div class="rca-beside">{beside()}</div>
                </div>
            }
            .into_any(),
        }
    };
    // Kept across a change of what is shown: which of the three it is.
    let kind = Memo::new(move |_| {
        (
            state.with(|s| match s {
                Load::Loading => 0,
                Load::Error(_) => 1,
                _ => 2,
            }),
            look.templates.get(),
        )
    });
    let body = move || {
        kind.track();
        untrack(body)
    };
    if phone {
        return view! {
            <div class="ct ct-phone rca">
                <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></div>
                <div class="ct-page">
                    <h1 class="t-large-title">{title}</h1>
                    {body}
                </div>
                {move || look.templates.get().then(|| view! { <div class="ct-form-bar">{add_button}</div> })}
            </div>
            {windows}
        }
        .into_any();
    }
    view! {
        <div class="rca rca-pc pc-page">
            <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
            <div class="cs-head"><h1 class="t-large-title">{title}</h1>{move || look.templates.get().then_some(add_button)}</div>
            {body}
        </div>
        {windows}
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Vec<Template> {
        ["a", "b", "rest"]
            .map(|id| Template {
                id: id.into(),
                who: if id == "rest" { "rest" } else { "batch" }.into(),
                batch: Some(2026),
                people: 86,
                ..Default::default()
            })
            .to_vec()
    }

    #[test]
    fn everyone_else_stays_last() {
        assert_eq!(ordered(&some(), 0, 3), Some(vec!["b".into(), "a".into()]));
        assert_eq!(ordered(&some(), 2, 0), None);
        assert_eq!(ordered(&some(), 1, 0), Some(vec!["b".into(), "a".into()]));
    }

    #[test]
    fn who_gets_it() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            plain(whom(Lang::En, &some()[0], true)),
            "Batch 2026, 86 people"
        );
        let today = Day::parse("2027-06-22").unwrap();
        assert_eq!(
            changed(Lang::En, "2027-06-22T10:40:05", today),
            "Today, 10:40"
        );
        assert_eq!(
            changed(Lang::En, "2027-06-21T10:40:05", today),
            "Mon 21 Jun"
        );
        assert_eq!(when(Lang::En, "2027-06-28", "10:00"), "Mon 28 Jun, 10:00");
        assert_eq!(when(Lang::En, "", "10:00"), "");
    }
}
