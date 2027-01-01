//! P6.20 Our members' projects (240:77017; PC 240:77317): chosen work of the best members, in
//! the order the club gives them, and one of them (240:77083). Its editor is P6.21.

use leptos::portal::Portal;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::achievements::{Page, Part, Row, Shot, WORK_KINDS};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RowEnd, SectionHeader, StateBlock,
    Switch,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::achievement::{Acts, Look, Moment, PageState, fact_rows, mate};
use crate::screens::achievements::{HomeState, Shots, Shown, video_mark};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::comma;
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::task_words::{say, sentences};
use crate::screens::ticket::failure;
use crate::screens::video::Originals;
use crate::screens::workshop_task_files::FileRows;
use crate::shared::load::Load;

/// "Bachelor project": its kind in the reader's words, or as it was written.
pub fn kind_words(lang: Lang, work: &str) -> String {
    const KEYS: [&str; 4] = ["mwk-bachelor", "mwk-master", "mwk-club", "mwk-personal"];
    match WORK_KINDS.iter().position(|k| *k == work) {
        Some(n) => t(lang, KEYS[n], None),
        None => work.trim().to_string(),
    }
}

/// "Bachelor project, 2026".
pub fn kind_line(lang: Lang, work: Option<&str>, day: Option<&str>) -> String {
    let kind = kind_words(lang, work.unwrap_or_default());
    let year = day.and_then(|d| d.get(..4)).unwrap_or_default().to_string();
    [kind, year]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(comma(lang))
}

/// "Rania Bouzid", or "Mehdi Saadi and team".
pub fn who(lang: Lang, names: &[String]) -> String {
    match names {
        [] => String::new(),
        [one] => one.clone(),
        [first, ..] => say(lang, "mwk-and-team", [("name", first.clone())]),
    }
}

/// "Rania Bouzid. Bachelor project, 2026".
pub fn line(lang: Lang, r: &Row) -> String {
    sentences([
        who(lang, &r.names),
        kind_line(lang, r.work.as_deref(), r.day.as_deref()),
    ])
}

#[derive(Clone, Copy)]
pub struct WorksActs {
    pub back: Callback<()>,
    pub open: Callback<String>,
    /// To the list that is ordered, and back from it.
    pub arrange: Callback<bool>,
    pub add: Callback<()>,
    pub write: Callback<String>,
    /// One is shown to everyone, or hidden.
    pub show: Callback<(String, bool)>,
    /// Their ids, in their new order.
    pub order: Callback<Vec<String>>,
    pub retry: Callback<()>,
}

/// The list as everyone sees it, and the one whoever writes it puts in order (240:77807).
#[component]
pub fn MemberWorks(
    #[prop(into)] state: Signal<HomeState>,
    #[prop(into)] arranging: Signal<bool>,
    shots: Shots,
    acts: WorksActs,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// The order, or who sees one, wasn't saved: its code.
    #[prop(into)]
    failed: Signal<Option<String>>,
    /// One that was just deleted, its Undo, or that it wasn't.
    #[prop(into)]
    note: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(h) if h.edits)));
    let arranges = Memo::new(move |_| arranging.get() && edits.get());
    let add = move || {
        view! { <Button label=tr("mwk-add") kind=ButtonKind::Quiet disabled=offline on_click=acts.add /> }
    };
    let card = move |r: Row| {
        let lang = ui.lang.get();
        let id = r.id.clone();
        let under = line(lang, &r);
        let key = r.cover.as_ref().map(Shot::key);
        view! {
            <li>
                <button type="button" class="mwk-card" on:click=move |_| acts.open.run(id.clone())>
                    {key.map(|key| view! { <span class="mwk-cover"><Shown key=key of=shots.large /></span> })}
                    <span class="t-headline mwk-name" dir="auto">{r.event.clone()}</span>
                    {(!under.is_empty()).then(|| view! { <span class="t-caption" dir="auto">{under}</span> })}
                </button>
            </li>
        }
    };
    let ordered = move |works: Vec<Row>| {
        let lang = ui.lang.get();
        let rows = works
            .iter()
            .map(|r| ReorderRow {
                key: r.id.clone(),
                label: r.event.clone(),
                caption: line(lang, r),
                lock: false,
            })
            .collect();
        let ids: Vec<String> = works.iter().map(|r| r.id.clone()).collect();
        let on_move = Callback::new(move |(from, to)| {
            if !offline.get_untracked()
                && let Some(ids) = moved(ids.clone(), from, to)
            {
                acts.order.run(ids);
            }
        });
        let all = StoredValue::new(works);
        let lead = Callback::new(move |n: usize| {
            let key = all.with_value(|a| a[n].cover.as_ref().map(Shot::key));
            view! { <span class="mwk-small">{key.map(|key| view! { <Shown key=key of=shots.small /> })}</span> }
                .into_any()
        });
        let more = Callback::new(move |n: usize| {
            let (id, name, shown) =
                all.with_value(|a| (a[n].id.clone(), a[n].event.clone(), !a[n].draft));
            let on = RwSignal::new(shown);
            Effect::new(move |was: Option<bool>| {
                let now = on.get();
                if was.is_some_and(|w| w != now) {
                    acts.show.run((id.clone(), now));
                }
                now
            });
            let label =
                Signal::derive(move || say(ui.lang.get(), "mwk-shown", [("name", name.clone())]));
            view! { <Switch on=on label=label disabled=offline /> }.into_any()
        });
        view! { <ReorderList rows=rows on_move=on_move on_open=acts.write more=more lead=lead /> }
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <ul class="mwk-list" aria-busy="true" aria-label=tr("clb-loading")>
                    {(0..2).map(|_| view! {
                        <li class="mwk-wait"><span class="sk mwk-cover"></span><span class="sk ach-sk-place"></span><span class="sk ach-sk-line"></span></li>
                    }).collect_view()}
                </ul>
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "mwk-not-loaded", code, acts.retry),
            Load::Ready(h) => {
                let old = move || {
                    let at = loaded_at.get();
                    (offline.get() || at.is_some()).then(|| offline_line(ui.lang.get(), at))
                };
                let none = h.works.is_empty().then(|| view! {
                    <div class="state-block"><IconView icon=Icon::Project size=32 /><h2 class="t-headline">{t(lang, "mwk-none", None)}</h2></div>
                });
                if arranges.get() {
                    return view! { {old} {none} {(!h.works.is_empty()).then(|| ordered(h.works))} }
                        .into_any();
                }
                view! {
                    {old}
                    {none}
                    <ul class="mwk-list">{h.works.into_iter().filter(|r| !r.draft).map(card).collect_view()}</ul>
                }
                .into_any()
            }
        }
    };
    let back = Callback::new(move |()| {
        if arranges.get_untracked() {
            acts.arrange.run(false);
        } else {
            acts.back.run(());
        }
    });
    let edit = move || {
        (edits.get() && !arranges.get()).then(|| {
            view! { <Button label=tr("clb-edit") kind=ButtonKind::Quiet on_click=Callback::new(move |()| acts.arrange.run(true)) /> }
        })
    };
    view! {
        <div class="pj-page mwk" class:cb-pane=!phone role="region" aria-label=tr("mwk-title")>
            {phone.then(|| view! {
                <nav class="cb-nav cb-nav-phone">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                    {edit}
                    {move || arranges.get().then(add)}
                </nav>
            })}
            {(!phone).then(|| view! {
                {move || arranges.get().then(|| view! {
                    <nav class="cb-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
                })}
            })}
            <header class="ach-head">
                <h1 class="t-large-title">{tr("mwk-title")}</h1>
                {(!phone).then_some(edit)}
            </header>
            {note.run()}
            {move || failure(ui.lang.get(), "mwk-not-changed", failed.get())}
            {body}
            {(!phone).then(|| view! { {move || arranges.get().then(|| view! { <div class="mwk-add">{add()}</div> })} })}
        </div>
    }
}

/// One of them (240:77083): what it is, who made it, its text, its files and its pictures.
#[component]
pub fn MemberWork(
    #[prop(into)] state: Signal<PageState>,
    look: Look,
    shots: Shots,
    originals: Originals,
    acts: Acts,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(p) if p.edits)));
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="ach-waits" role="status" aria-label=tr("clb-loading")>
                    <span class="sk mwk-cover"></span>
                    <span class="sk ach-sk-place"></span><span class="sk ach-sk-line"></span>
                    <span class="sk ach-sk-text"></span><span class="sk ach-sk-text"></span>
                </div>
            }
            .into_any(),
            Load::Error(code) if code == "W-404" => view! {
                <StateBlock icon=Icon::Project title=t(lang, "mwk-gone", None) body=t(lang, "ach-gone-body", None)
                    action=Box::new(move || view! { <Button label=tr("mwk-title") kind=ButtonKind::Secondary on_click=acts.back /> }.into_any()) />
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "mwk-one-not-loaded", code, acts.retry),
            Load::Ready(p) => {
                let old = move || {
                    let at = loaded_at.get();
                    (offline.get() || at.is_some()).then(|| offline_line(ui.lang.get(), at))
                };
                view! { {old} {whole(lang, &p, look, shots, acts)} }.into_any()
            }
        }
    };
    let over = move || {
        state.with(|s| match s {
            Load::Ready(p) => {
                let all: Vec<Shot> = p.covers.iter().chain(&p.moments).cloned().collect();
                let all = StoredValue::new(all);
                Some(view! {
                    <Show when=move || look.moment.get()>
                        <Portal><Moment all=all.get_value() look=look shots=shots originals=originals /></Portal>
                    </Show>
                })
            }
            _ => None,
        })
    };
    view! {
        <div class="pj-page mwk-one" class:cb-pane=!phone role="region" aria-label=tr("mwk-title")>
            <nav class="cb-nav" class:cb-nav-phone=phone>
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                <span class="ach-buttons">
                    {move || edits.get().then(|| view! { <Button label=tr("clb-edit") kind=ButtonKind::Quiet on_click=acts.edit /> })}
                    {move || ready.get().then(|| view! { <IconButton icon=Icon::Share label=tr("wp-share") on_click=acts.share /> })}
                </span>
            </nav>
            {move || look.copied.get().then(|| view! { <p class="t-label-regular pj-quiet" role="status">{tr("ach-copied")}</p> })}
            {body}
            {over}
        </div>
    }
}

fn whole(lang: Lang, p: &Page, look: Look, shots: Shots, acts: Acts) -> impl IntoView + use<> {
    let word = move |k: &'static str| t(lang, k, None);
    let open = move |n: usize| {
        look.at.set(n);
        look.moment.set(true);
    };
    let pictures: Vec<Shot> = p.covers.iter().chain(&p.moments).cloned().collect();
    let named = move |s: &Shot| {
        s.caption.clone().unwrap_or_else(|| {
            word(if s.is_video() {
                "ach-a-video"
            } else {
                "ach-picture"
            })
        })
    };
    let cover = pictures.first().map(|s| {
        view! {
            <button type="button" class="ach-tile mwk-cover" aria-label=named(s) on:click=move |_| open(0)>
                <Shown key=s.key() of=shots.large />
                {s.is_video().then(video_mark)}
            </button>
        }
    });
    let tiles = (pictures.len() > 1).then(|| {
        let tiles = pictures
            .iter()
            .enumerate()
            .map(|(n, s)| {
                view! {
                    <button type="button" class="ach-tile" aria-label=named(s) on:click=move |_| open(n)>
                        <Shown key=s.key() of=shots.small />
                        {s.is_video().then(video_mark)}
                    </button>
                }
            })
            .collect_view();
        view! { <div class="ach-tiles mwk-tiles">{tiles}</div> }
    });
    // Alone, somebody has what it is under their name; a team has it over theirs.
    let what = kind_line(lang, p.row.work.as_deref(), p.row.day.as_deref());
    let what_over = (p.team.len() != 1 && !what.is_empty())
        .then(|| view! { <p class="t-label-regular pj-quiet" dir="auto">{what.clone()}</p> });
    let people = match p.team.as_slice() {
        [] => None,
        [one] => {
            let m = one.clone();
            let row = move || {
                let opens = acts.person.get().zip(m.id.clone()).map(|(open, id)| {
                    let who = (id, m.name.clone());
                    Callback::new(move |()| open.run(who.clone()))
                });
                let (name, under) = (m.name.clone(), what.clone());
                match opens {
                    Some(go) if !under.is_empty() => view! { <ListRow title=name caption=under end=RowEnd::Chevron on_click=go /> }.into_any(),
                    Some(go) => view! { <ListRow title=name end=RowEnd::Chevron on_click=go /> }.into_any(),
                    None => view! {
                        <div class="row"><span class="row-text">
                            <span class="row-title t-body" dir="auto">{name}</span>
                            {(!under.is_empty()).then(|| view! { <span class="row-caption t-caption" dir="auto">{under}</span> })}
                        </span></div>
                    }.into_any(),
                }
            };
            Some(view! { <ListCard>{row}</ListCard> }.into_any())
        }
        all => {
            let rows = all
                .iter()
                .cloned()
                .map(|m| mate(m, acts, true))
                .collect_view();
            Some(view! { <ListCard>{rows}</ListCard> }.into_any())
        }
    };
    let parts = p
        .parts
        .iter()
        .filter_map(|x| match x {
            Part::Text { title, body } => {
                let title = Some(title.trim().to_string()).filter(|s| !s.is_empty());
                let body = body.clone();
                Some(view! {
                    <section class="ach-part">
                        {title.map(|s| view! { <SectionHeader title=s /> })}
                        <RichRead blocks=body files=None />
                    </section>
                })
            }
            _ => None,
        })
        .collect_view();
    let facts: Vec<(String, String)> = p
        .parts
        .iter()
        .filter_map(|x| match x {
            Part::Fact { label, value } => Some((label.clone(), value.clone())),
            _ => None,
        })
        .collect();
    let failed = move || {
        look.failed.get().map(|m| view! {
            <p class="form-message form-message-error t-label-regular" role="alert"><IconView icon=Icon::Alert size=18 /><span>{m}</span></p>
        })
    };
    view! {
        {cover}
        <h1 class="t-large-title" dir="auto">{p.row.event.clone()}</h1>
        {p.row.draft.then(|| view! { <p class="t-label-regular pj-quiet">{word("mwk-hidden")}</p> })}
        {what_over}
        {people}
        {parts}
        {(!facts.is_empty()).then(|| fact_rows(facts))}
        {failed}
        <FileRows files=p.files.clone() on_open=acts.file handed=true />
        {tiles}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_says_who_and_what() {
        let mut r = Row {
            names: vec!["Rania Bouzid".into()],
            work: Some("bachelor".into()),
            day: Some("2026-01-01".into()),
            ..Row::default()
        };
        assert_eq!(line(Lang::En, &r), "Rania Bouzid. Bachelor project, 2026");
        r.names.push("Karim Lounis".into());
        r.work = Some("Summer school".into());
        r.day = None;
        assert!(line(Lang::En, &r).ends_with("and team. Summer school"));
        r.names.clear();
        r.work = Some(String::new());
        assert_eq!(line(Lang::En, &r), "");
    }
}
