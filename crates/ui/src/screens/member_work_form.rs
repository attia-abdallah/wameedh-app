//! P6.21 The editor of a member's project (240:77886; PC 453:155046): only its title is asked
//! for (R78). It is an achievement's form underneath: the same pictures, files and parts.

use leptos::html;
use leptos::prelude::*;
use wameedh_supa::achievements::{Mate, Part, WORK_KINDS};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, OwnChoice, RichText, RowEnd,
    Select, SelectOption, Sheet, TextField, sending, too_big,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::achievement_form::{
    AchievementForm, FormActs, MediaChooser, Note, PARTS, ResultParts, ShotSheet, Spot, chosen,
    focus, kind_line, part_mark,
};
use crate::screens::achievements::{Shots, Shown};
use crate::screens::member_works::{kind_words, who};
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::session_files::{AttachFiles, Going};
use crate::screens::sessions::PickBox;
use crate::screens::task_words::say;
use crate::screens::ticket::failure;
use crate::screens::ticket_words::found_under;

/// The windows over the form, each opened from its row.
#[derive(Clone, Copy)]
pub struct Windows {
    pub people: RwSignal<bool>,
    pub pictures: RwSignal<bool>,
    pub files: RwSignal<bool>,
    pub parts: RwSignal<bool>,
}

impl Windows {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Self {
        let off = || RwSignal::new(false);
        Self {
            people: off(),
            pictures: off(),
            files: off(),
            parts: off(),
        }
    }
}

#[component]
pub fn MemberWorkForm(
    form: AchievementForm,
    over: Windows,
    phone: bool,
    shots: Shots,
    /// This year: the years to choose from go back from the next one.
    year: i32,
    #[prop(into)] offline: Signal<bool>,
    acts: FormActs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let root = NodeRef::<html::Div>::new();
    let no_title = Signal::derive(move || {
        (form.tried.get() && form.event.with(|n| n.trim().is_empty()))
            .then(|| t(ui.lang.get(), "mwk-no-title", None))
    });
    let saving = Signal::derive(move || form.saving.with(Option::is_some));
    let save = Callback::new(move |()| {
        form.tried.set(true);
        form.note.set(None);
        if untrack(|| no_title.get().is_some()) {
            return focus(root, "[aria-invalid=\"true\"]", 30);
        }
        // A new one shows at once; one that is hidden stays so.
        acts.save.run(!form.there.get_untracked());
    });
    let save_button = move || {
        view! {
            <Button label=tr("profile-save") busy=saving
                disabled=Signal::derive(move || offline.get() || form.is_sending() || saving.get()) on_click=save />
        }
    };
    let message = move || {
        let lang = ui.lang.get();
        if offline.get() {
            return Some(view! {
                <p class="offline-message t-label-regular" role="status"><IconView icon=Icon::Offline size=18 /><span>{t(lang, "ct-form-offline", None)}</span></p>
            }.into_any());
        }
        match form.note.get()? {
            Note::NotSaved(c) | Note::NotPublished(c) => {
                failure(lang, "prj-not-saved", Some(c)).map(IntoAny::into_any)
            }
            Note::Wrong(m) => Some(wrong(m)),
            Note::Published | Note::Saved => None,
        }
    };

    // What it is -----------------------------------------------------------------
    let member = Signal::derive(move || {
        let lang = ui.lang.get();
        let names = form
            .team
            .with(|v| v.iter().map(|m| m.name.clone()).collect::<Vec<_>>());
        if names.is_empty() {
            t(lang, "mwk-choose-member", None)
        } else {
            who(lang, &names)
        }
    });
    let kind = RwSignal::new(form.work.get_untracked().unwrap_or_default());
    Effect::new(move |_| {
        let now = kind.get();
        if form.work.with_untracked(|w| w.as_deref() != Some(&now)) {
            form.work.set(Some(now));
        }
    });
    let kinds = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all: Vec<SelectOption> = WORK_KINDS
            .iter()
            .map(|k| SelectOption {
                value: (*k).into(),
                label: kind_words(lang, k),
            })
            .collect();
        kind.with(|k| {
            if !k.is_empty() && !WORK_KINDS.contains(&k.as_str()) {
                all.push(SelectOption {
                    value: k.clone(),
                    label: k.clone(),
                });
            }
        });
        all
    });
    let own = OwnChoice {
        offer: Callback::new(move |typed: String| {
            let typed = typed.trim().to_string();
            let small = typed.to_lowercase();
            let there = kinds.with(|k| k.iter().any(|o| o.label.to_lowercase() == small));
            (!typed.is_empty() && !there)
                .then(|| say(ui.lang.get(), "ach-add-name", [("name", typed)]))
        }),
        add: Callback::new(move |typed: String| {
            kind.set(typed.trim().chars().take(60).collect());
        }),
    };
    let chosen_year = RwSignal::new(
        form.day
            .with_untracked(|d| d.get(..4).unwrap_or_default().to_string()),
    );
    Effect::new(move |was: Option<String>| {
        let now = chosen_year.get();
        if was.is_some_and(|w| w != now) {
            form.day.set(if now.is_empty() {
                now.clone()
            } else {
                format!("{now}-01-01")
            });
        }
        now
    });
    let years = (1998..=year + 1)
        .rev()
        .map(|y| SelectOption {
            value: y.to_string(),
            label: y.to_string(),
        })
        .collect::<Vec<_>>();
    let count = move |n: usize, none: &'static str| {
        if n == 0 {
            t(ui.lang.get(), none, None)
        } else {
            n.to_string()
        }
    };
    let pictures = Signal::derive(move || count(form.moments.with(Vec::len), "mwk-none-added"));
    let files = Signal::derive(move || count(form.files.files.with(Vec::len), "mwk-none-added"));

    let part = RwSignal::new(String::new());
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        PARTS
            .iter()
            .map(|(k, w, _)| (k.to_string(), t(lang, w, None)))
            .collect::<Vec<_>>()
    });
    let add_part = Callback::new(move |what: String| {
        let add = |p: Part| {
            if let Some(p) = form.piece(p) {
                form.parts.update(|v| v.push(p));
                focus(root, "[data-part]:last-of-type input", 60);
            }
        };
        match what.as_str() {
            "text" => add(Part::Text {
                title: t(ui.lang.get_untracked(), "ach-story", None),
                body: Vec::new(),
            }),
            "fact" => add(Part::Fact {
                label: String::new(),
                value: String::new(),
            }),
            "link" | "file" => over.files.set(true),
            "person" => over.people.set(true),
            _ => over.pictures.set(true),
        }
    });
    let fields = view! {
        <div class="ach-fields mwk-fields" node_ref=root>
            <TextField label=tr("mwk-name") value=form.event error=no_title autocomplete="off" />
            <PickBox label=tr("mwk-member") shown=member on_click=Callback::new(move |()| over.people.set(true)) />
            <div class="ach-side-by-side">
                <Select label=tr("mwk-kind") options=kinds value=kind search=tr("mwk-kind-search") own=own />
                <Select label=tr("mwk-year") options=Signal::stored(years) value=chosen_year />
            </div>
            <ListCard>
                <ListRow title=tr("ach-part-pictures") caption=pictures end=RowEnd::Chevron on_click=Callback::new(move |()| over.pictures.set(true)) />
                <ListRow title=tr("mwk-files") caption=files end=RowEnd::Chevron on_click=Callback::new(move |()| over.files.set(true)) />
            </ListCard>
            <RichText label=tr("ach-part-text") value=form.body disabled=saving files=None />
            <ResultParts form=form />
            <div class="mwk-more">
                <span class="menu-anchor">
                    <Button label=tr("ach-add-part") kind=ButtonKind::Secondary on_click=Callback::new(move |()| over.parts.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("ach-add-part") options=options value=part open=over.parts phone=phone on_pick=add_part lead=part_mark />
                </span>
            </div>
            {(!phone).then(save_button)}
            {move || form.there.get().then(|| view! {
                <div class="ach-delete"><Button label=tr("mwk-delete") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| form.delete_open.set(true)) /></div>
            })}
        </div>
    };
    view! {
        <div class="pj-page mwk-form" class:cb-pane=!phone role="region" aria-label=tr("mwk-title")>
            <nav class="cb-nav" class:cb-nav-phone=phone>
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                {phone.then(save_button)}
            </nav>
            {message}
            {fields}
            <People form=form open=over.people />
            <Pictures form=form open=over.pictures shots=shots acts=acts />
            <Sheet open=over.files title=tr("mwk-files") form=true actions=Box::new(move || view! {
                <Button label=tr("ach-done") on_click=Callback::new(move |()| over.files.set(false)) />
            }.into_any())>
                <AttachFiles form=form.files can_edit=true attach=Some(acts.attach) button="mwk-add-file" />
            </Sheet>
            <Sheet open=form.delete_open title=tr("mwk-delete-sure") body=tr("mwk-delete-what") confirm_dialog=true actions=Box::new(move || view! {
                <Button label=tr("ach-delete-yes") kind=ButtonKind::Destructive on_click=Callback::new(move |()| { form.delete_open.set(false); acts.delete.run(()); }) />
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.delete_open.set(false)) />
            }.into_any()) />
            <MediaChooser form=form shots=shots phone=phone acts=acts />
            <ShotSheet form=form shots=shots />
        </div>
    }
}

fn wrong(m: String) -> AnyView {
    view! { <p class="form-message form-message-error t-label-regular" role="alert"><IconView icon=Icon::Alert size=18 /><span>{m}</span></p> }
        .into_any()
}

/// Who made it: the first one is named in the list, "and team" stands for the others.
#[component]
fn People(form: AchievementForm, open: RwSignal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let there = move || {
        let lang = ui.lang.get();
        let all = form.team.get();
        (!all.is_empty()).then(|| {
            let rows = all
                .into_iter()
                .enumerate()
                .map(|(n, m)| {
                    let off = say(lang, "sf-take-off", [("name", m.name.clone())]);
                    view! {
                        <div class="row">
                            <span class="row-text"><span class="row-title t-body" dir="auto">{m.name}</span></span>
                            <IconButton icon=Icon::Close label=off on_click=Callback::new(move |()| form.team.update(|v| { if n < v.len() { v.remove(n); } })) />
                        </div>
                    }
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        })
    };
    let found = move || {
        let lang = ui.lang.get();
        let typed = form.finder.words.with(|w| w.trim().to_string());
        if typed.chars().count() < 2 {
            return None;
        }
        let row = |m: Mate, title: String, under: String| {
            view! { <ListRow title=title caption=under end=RowEnd::Nothing on_click=Callback::new(move |()| { form.put_in(m.clone()); }) /> }
        };
        let people = form
            .finder
            .found
            .get()
            .into_iter()
            .map(|p| {
                let under = found_under(lang, &p).unwrap_or_default();
                let m = Mate {
                    id: Some(p.id),
                    name: p.name.clone(),
                    part: None,
                };
                row(m, p.name, under)
            })
            .collect_view();
        let m = Mate {
            name: typed.chars().take(120).collect(),
            ..Mate::default()
        };
        let as_typed = say(lang, "ach-add-name", [("name", m.name.clone())]);
        let alone = row(m, as_typed, t(lang, "ach-add-name-who", None));
        Some(view! { <ListCard>{people}{alone}</ListCard> })
    };
    view! {
        <Sheet open=open title=tr("mwk-member") form=true actions=Box::new(move || view! {
            <Button label=tr("ach-done") on_click=Callback::new(move |()| open.set(false)) />
        }.into_any())>
            {there}
            <div class="ach-find"><TextField label=tr("ach-add-person") value=form.finder.words helper=tr("mwk-person-hint") autocomplete="off" /></div>
            {found}
        </Sheet>
    }
}

/// Its pictures and videos, in order: the first is the one the list shows.
#[component]
fn Pictures(
    form: AchievementForm,
    open: RwSignal<bool>,
    shots: Shots,
    acts: FormActs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<html::Input>::new();
    let failed = RwSignal::new(None::<String>);
    Effect::new(move |_| {
        open.track();
        failed.set(None);
    });
    let send = move |all: Vec<web_sys::File>| {
        failed.set(None);
        for f in all {
            let lang = ui.lang.get_untracked();
            let (name, size, kind) = (f.name(), f.size() as u64, f.type_());
            if !kind.starts_with("image/") && !kind.starts_with("video/") {
                failed.set(Some(say(lang, "ach-shot-kind", [("name", name)])));
                continue;
            }
            if let Some(limit) = form.files.limits.get_untracked().of(&kind, false)
                && size > limit
            {
                failed.set(Some(too_big(lang, &name, size, limit)));
                continue;
            }
            acts.send.run((Spot::Moment, f));
        }
    };
    let rows = move || {
        let lang = ui.lang.get();
        let all = form.moments.get();
        if all.is_empty() {
            return None;
        }
        let rows = all
            .iter()
            .enumerate()
            .map(|(n, r)| ReorderRow {
                key: r.key.to_string(),
                label: r
                    .of
                    .caption
                    .clone()
                    .unwrap_or_else(|| kind_line(lang, &r.of)),
                caption: match r.going {
                    Going::Sending(p) => sending(lang, p),
                    _ if n == 0 => t(lang, "mwk-cover", None),
                    _ => String::new(),
                },
                lock: false,
            })
            .collect();
        let on_move = Callback::new(move |(from, to)| {
            if let Some(v) = form.moments.with_untracked(|v| moved(v.clone(), from, to)) {
                form.moments.set(v);
            }
        });
        let all = StoredValue::new(all);
        let lead = Callback::new(move |n: usize| {
            let key = all.with_value(|a| (a[n].going == Going::There).then(|| a[n].of.key()));
            view! { <span class="mwk-small">{key.map(|key| view! { <Shown key=key of=shots.small /> })}</span> }
                .into_any()
        });
        let more = Callback::new(move |n: usize| {
            let (key, name) = all.with_value(|a| (a[n].key, kind_line(lang, &a[n].of)));
            let off = say(lang, "sf-take-off", [("name", name)]);
            view! { <IconButton icon=Icon::Close label=off on_click=Callback::new(move |()| form.take_out(key)) /> }
                .into_any()
        });
        let caption = Callback::new(move |key: String| form.shot.set(key.parse().ok()));
        Some(
            view! { <ReorderList rows=rows on_move=on_move on_open=caption more=more lead=lead /> },
        )
    };
    view! {
        <Sheet open=open title=tr("ach-part-pictures") form=true actions=Box::new(move || view! {
            <Button label=tr("ach-done") on_click=Callback::new(move |()| open.set(false)) />
        }.into_any())>
            {rows}
            {move || failed.get().map(wrong)}
            <div class="ach-choose">
                <Button label=tr("ach-choose-media") kind=ButtonKind::Secondary on_click=Callback::new(move |()| form.choose(Spot::Moment)) />
                <Button label=tr("ach-upload") kind=ButtonKind::Quiet on_click=Callback::new(move |()| if let Some(i) = input.get_untracked() { i.click() }) />
                <input type="file" hidden multiple accept="image/*,video/*" node_ref=input on:change=move |_| send(chosen(input)) />
            </div>
        </Sheet>
    }
}
