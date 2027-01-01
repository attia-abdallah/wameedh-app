//! One project (P6.07, 237:79886): what it is for, its mentor, who it looks for, its team, and
//! asking to join it (237:80006), in a sheet or a window.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::projects::Page;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, OwnChoice, RichRead, RowEnd, SectionHeader,
    Select, SelectOption, Sheet, SkeletonRow, StateBlock, TextArea, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::screens::contact_page::said_part;
use crate::screens::contacts::{capital, not_loaded};
use crate::screens::ticket::failure;
use crate::screens::ticket_words::{args, day_said};
use crate::shared::direction::dir_of;
use crate::shared::load::Load;

pub type PageState = Load<Page>;

/// Asking to join: what is written stays until it is sent.
#[derive(Clone, Copy)]
pub struct Asking {
    pub open: RwSignal<bool>,
    pub part: RwSignal<String>,
    pub why: RwSignal<String>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// A visitor asked: "Log in to ask to join".
    pub log_in: RwSignal<bool>,
}

impl Asking {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            part: RwSignal::new(String::new()),
            why: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            log_in: RwSignal::new(false),
        }
    }

    pub fn clear(&self) {
        for s in [self.part, self.why] {
            s.set(String::new());
        }
        for s in [self.open, self.busy, self.log_in] {
            s.set(false);
        }
        self.failed.set(None);
    }
}

impl Default for Asking {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    /// The project space, for who is on it.
    pub space: Callback<String>,
    pub retry: Callback<()>,
    /// Somebody's profile: id and name.
    pub person: Callback<(String, String)>,
    pub ask: Callback<()>,
    pub withdraw: Callback<()>,
    pub log_in: Callback<()>,
    pub create: Callback<()>,
}

/// The parts somebody can take, out of who it looks for: "Embedded C, mechanics".
pub fn parts_of(looking: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let split = looking
        .split([',', '،', ';', '؛', '\n'])
        .flat_map(|s| s.split(" and "))
        .flat_map(|s| s.split(" et "));
    for p in split {
        let p = capital(p.trim().trim_end_matches('.'));
        if !p.is_empty() && !all.contains(&p) {
            all.push(p);
        }
    }
    all
}

fn left(lang: Lang, p: &Page) -> Option<String> {
    let all = p.row.places?;
    Some(match p.row.left {
        Some(0) | None => t(lang, "prj-none-left-short", None),
        Some(n) => t(
            lang,
            "prj-left-of",
            Some(&args([("left", n.into()), ("all", all.into())])),
        ),
    })
}

/// What stands at the bottom: a button, or where the reader stands.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Foot {
    Nothing,
    /// They are on it: the project space.
    Inside(String),
    Ask,
    Asked(String),
    Said {
        line: String,
        again: bool,
    },
}

fn foot(lang: Lang, p: &Page, visitor: bool, today: Day) -> Foot {
    let line = |line: String| Foot::Said { line, again: false };
    if p.inside || p.runs && !p.can_ask {
        return Foot::Inside(p.row.id.clone());
    }
    if let Some(day) = &p.asked_on {
        let day = day_said(lang, day, today);
        return Foot::Asked(t(lang, "prj-asked", Some(&args([("day", day.into())]))));
    }
    if p.row.hidden_on.is_some() {
        return Foot::Nothing;
    }
    if let Some(name) = &p.elsewhere {
        return line(t(
            lang,
            "prj-elsewhere",
            Some(&args([("name", name.clone().into())])),
        ));
    }
    let full = p.row.left == Some(0);
    if let Some(r) = &p.refused {
        let said = match (&r.by, &r.word) {
            (Some(by), Some(word)) => t(
                lang,
                "prj-refused-word",
                Some(&args([
                    ("name", by.clone().into()),
                    ("word", word.clone().into()),
                ])),
            ),
            (None, Some(word)) => t(
                lang,
                "prj-refused-said",
                Some(&args([("word", word.clone().into())])),
            ),
            _ => [t(lang, "prj-not-this-time", None)].sentences(),
        };
        return Foot::Said {
            line: said,
            again: p.can_ask && !full,
        };
    }
    if full {
        return line(t(lang, "prj-full", None));
    }
    if visitor || p.can_ask {
        Foot::Ask
    } else {
        line(t(lang, "prj-not-open", None))
    }
}

#[component]
pub fn Project(
    #[prop(into)] state: Signal<PageState>,
    asking: Asking,
    acts: Acts,
    today: Day,
    phone: bool,
    #[prop(into)] visitor: Signal<bool>,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = move |p: Page| {
        let lang = ui.lang.get();
        let person = |id: &str, name: &str| {
            let one = (id.to_string(), name.to_string());
            Callback::new(move |()| acts.person.run(one.clone()))
        };
        // Who isn't signed in sees names, and nobody's page.
        let end = || match visitor.get() {
            true => RowEnd::Nothing,
            false => RowEnd::Chevron,
        };
        let name_row = |title: String, caption: Option<String>, id: &str, name: &str| {
            let caption = caption.unwrap_or_default();
            match (caption.is_empty(), visitor.get()) {
                (true, true) => view! { <ListRow title=title end=end() /> }.into_any(),
                (true, false) => view! { <ListRow title=title end=end() on_click=person(id, name) /> }.into_any(),
                (false, true) => view! { <ListRow title=title caption=caption end=end() /> }.into_any(),
                (false, false) => view! { <ListRow title=title caption=caption end=end() on_click=person(id, name) /> }.into_any(),
            }
        };
        let mentor = p.row.mentor.clone();
        let facts = [
            mentor
                .as_ref()
                .map(|m| name_row(t(lang, "prj-mentor", None), Some(m.name.clone()), &m.id, &m.name)),
            p.row.looking.as_ref().map(|l| {
                let l = capital(l);
                view! { <ListRow title=t(lang, "prj-looking", None) end=RowEnd::Value(Signal::stored(l)) /> }.into_any()
            }),
            left(lang, &p).map(|l| {
                view! { <ListRow title=t(lang, "prj-places", None) end=RowEnd::Value(Signal::stored(l)) /> }.into_any()
            }),
        ]
        .into_iter()
        .flatten()
        .chain(p.parts.iter().map(|x| said_part(lang, x)))
        .collect::<Vec<_>>();
        let facts = (!facts.is_empty()).then(|| view! { <ListCard>{facts}</ListCard> });
        let team = p.team.clone().map(|team| {
            let mates = team
                .into_iter()
                .map(|m| name_row(m.name.clone(), m.part.clone(), &m.id, &m.name));
            let rows = mentor
                .iter()
                .map(|m| {
                    name_row(
                        m.name.clone(),
                        Some(t(lang, "prj-mentor", None)),
                        &m.id,
                        &m.name,
                    )
                })
                .chain(mates)
                .collect::<Vec<_>>();
            (!rows.is_empty()).then(|| {
                view! {
                    <SectionHeader title=tr("prj-team") />
                    <ListCard>{rows}</ListCard>
                }
            })
        });
        let hidden = p.row.hidden_on.as_ref().map(|d| {
            let day = day_said(lang, d, today);
            view! { <p class="t-label-regular pj-quiet">{t(lang, "prj-hidden-since", Some(&args([("day", day.into())])))}</p> }
        });
        let foot = foot(lang, &p, visitor.get(), today);
        let ask = Callback::new(move |()| {
            if visitor.get_untracked() {
                asking.log_in.set(true);
            } else {
                asking.failed.set(None);
                asking.open.set(true);
            }
        });
        let not_done = move || {
            (!asking.open.get())
                .then(|| failure(ui.lang.get(), "prj-not-saved", asking.failed.get()))
        };
        let foot = match foot {
            Foot::Nothing => None,
            Foot::Inside(id) => Some(
                view! { <Button label=tr("psp-open") on_click=Callback::new(move |()| acts.space.run(id.clone())) /> }.into_any(),
            ),
            Foot::Ask => Some(view! { <Button label=tr("prj-ask") disabled=offline on_click=ask /> }.into_any()),
            Foot::Asked(line) => Some(
                view! {
                    <p class="t-label-regular pj-said" role="status">{line}</p>
                    <Button label=tr("prj-withdraw") kind=ButtonKind::Quiet busy=asking.busy disabled=offline on_click=acts.withdraw />
                }
                .into_any(),
            ),
            Foot::Said { line, again } => Some(
                view! {
                    <p class="t-label-regular pj-said">{line}</p>
                    {again.then(|| view! { <Button label=tr("prj-ask-again") kind=ButtonKind::Quiet disabled=offline on_click=ask /> })}
                }
                .into_any(),
            ),
        }
        .map(|f| view! { <div class="pj-foot" class:pj-bar=phone>{not_done}<div class="pj-foot-row">{f}</div></div> });
        let (here, bar) = if phone { (None, foot) } else { (foot, None) };
        let title = p.row.name.clone();
        let dir = dir_of(&wameedh_supa::text::plain(&p.objective));
        let objective = (!p.objective.is_empty())
            .then(|| view! { <div class="t-body pj-objective" dir=dir><RichRead blocks=p.objective.clone() /></div> });
        view! {
            <div class="pj-page">
                <h1 class="t-large-title" dir=dir_of(&title)>{title.clone()}</h1>
                {hidden}
                {objective}
                {facts}
                {team}
                {here}
            </div>
            {bar}
        }
        .into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! {
                <div class="pj-page ib-loading" role="status" aria-label=tr("prj-loading")>
                    {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) if code == "W-404" => view! {
                <div class="pj-page">
                    <StateBlock icon=Icon::Projects title=tr("prj-gone") body=tr("prj-gone-body")
                        action=Box::new(move || view! {
                            <Button label=tr("prj-all") kind=ButtonKind::Secondary on_click=acts.back />
                        }.into_any()) />
                </div>
            }
            .into_any(),
            Load::Error(code) => view! {
                <div class="pj-page">{not_loaded(lang, "prj-one-error", code, acts.retry)}</div>
            }
            .into_any(),
            Load::Ready(p) => page(p),
        }
    };
    view! {
        {phone.then(|| view! {
            <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /></div>
        })}
        {body}
        <AskSheet state=state asking=asking acts=acts />
    }
}

/// Asking to join, and for a visitor the way in (237:80723).
#[component]
fn AskSheet(#[prop(into)] state: Signal<PageState>, asking: Asking, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let of = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => (
                p.row.name.clone(),
                parts_of(p.row.looking.as_deref().unwrap_or_default()),
            ),
            _ => Default::default(),
        })
    });
    let title = Signal::derive(move || {
        t(
            ui.lang.get(),
            "prj-ask-name",
            Some(&args([("name", of.get().0.into())])),
        )
    });
    // Another part than those it looks for: what is typed can be taken.
    let own = OwnChoice {
        offer: Callback::new(move |typed: String| {
            let typed = typed.trim().to_string();
            let there = typed.is_empty() || of.with_untracked(|o| o.1.contains(&typed));
            (!there).then(|| {
                t(
                    ui.lang.get_untracked(),
                    "prj-part-own",
                    Some(&args([("part", typed.into())])),
                )
            })
        }),
        add: Callback::new(move |typed: String| asking.part.set(typed.trim().into())),
    };
    let options = Signal::derive(move || {
        let mut all = of.get().1;
        let mine = asking.part.get();
        if !mine.is_empty() && !all.contains(&mine) {
            all.push(mine);
        }
        all.into_iter()
            .map(|p| SelectOption {
                value: p.clone(),
                label: p,
            })
            .collect::<Vec<_>>()
    });
    let part = move || {
        if of.with(|o| o.1.is_empty()) {
            return view! { <TextField label=tr("prj-part") value=asking.part autocomplete="off" /> }
                .into_any();
        }
        view! { <Select label=tr("prj-part") options=options value=asking.part search=tr("prj-part-search") own=own /> }
            .into_any()
    };
    let close = Callback::new(move |()| {
        if !asking.busy.get_untracked() {
            asking.open.set(false);
        }
    });
    view! {
        <Sheet open=asking.open title=title form=true on_close=close actions=Box::new(move || view! {
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=asking.busy on_click=close />
            <Button label=tr("prj-send") busy=asking.busy on_click=acts.ask />
        }.into_any())>
            {part}
            <TextArea label=tr("prj-why") value=asking.why />
            {move || failure(ui.lang.get(), "prj-not-sent", asking.failed.get())}
        </Sheet>
        <Sheet open=asking.log_in title=tr("prj-log-in") form=true actions=Box::new(move || view! {
            <Button label=tr("signup-title") kind=ButtonKind::Quiet on_click=Callback::new(move |()| {
                asking.log_in.set(false);
                acts.create.run(());
            }) />
            <Button label=tr("login-title") on_click=Callback::new(move |()| {
                asking.log_in.set(false);
                acts.log_in.run(());
            }) />
        }.into_any()) />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::projects::{Refused, Row};

    const TODAY: Day = Day {
        year: 2026,
        month: 12,
        day: 8,
    };

    #[test]
    fn the_parts_it_looks_for() {
        assert_eq!(
            parts_of("Embedded C and mechanics"),
            ["Embedded C", "Mechanics"]
        );
        assert_eq!(parts_of("Rust, PCB design, Rust."), ["Rust", "PCB design"]);
        assert_eq!(parts_of("لغة C، الميكانيكا").len(), 2);
        assert!(parts_of(" ").is_empty());
    }

    #[test]
    fn where_the_reader_stands() {
        let p = Page {
            can_ask: true,
            row: Row {
                places: Some(6),
                left: Some(3),
                ..Row::default()
            },
            ..Page::default()
        };
        let foot = |p: &Page| foot(Lang::En, p, false, TODAY);
        assert_eq!(foot(&p), Foot::Ask);
        let mut full = p.clone();
        full.row.left = Some(0);
        assert!(matches!(foot(&full), Foot::Said { again: false, .. }));
        let refused = Page {
            refused: Some(Refused::default()),
            ..p.clone()
        };
        assert!(matches!(foot(&refused), Foot::Said { again: true, .. }));
        let asked = Page {
            asked_on: Some("2026-12-08".into()),
            ..refused
        };
        assert!(matches!(foot(&asked), Foot::Asked(_)));
        let inside = Page {
            inside: true,
            row: Row {
                id: "p1".into(),
                ..Row::default()
            },
            ..asked
        };
        assert_eq!(foot(&inside), Foot::Inside("p1".into()));
    }
}
