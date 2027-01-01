//! A meeting (P7.14: 407:50491, added to 407:50555, closed 408:84835), its report (408:84604,
//! 408:84727), who came (408:84673), who can see it (408:84782), and the page it prints.

use std::collections::{BTreeSet, HashMap};

use leptos::portal::Portal;
use leptos::prelude::*;
use serde_json::Value;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::meetings::{Added, Answer, Page, SeenBy};
use wameedh_supa::tasks::TaskFile;
use wameedh_supa::text::{Block, Piece};
use wameedh_supa::workshops::FormQuestion;
use wameedh_words::note::moment;

use crate::app::Ui;
use crate::controls::menu::ChoiceMenu;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RichRead, RichText, RowEnd, Sheet,
    SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::applications::answer_words;
use crate::screens::apply_form::{Answers, ApplyQuestions, is_empty};
use crate::screens::contacts::{comma, not_loaded};
use crate::screens::feedback_answers::picks;
use crate::screens::form_builder::FormBuilder;
use crate::screens::form_question::FormQuestionEditor;
use crate::screens::meeting_form::invited_line;
use crate::screens::ticket::failure;
use crate::screens::ticket_files::{FileNote, FileRows, Files, SendFile, size};
use crate::screens::ticket_words::{args, day_said};
use crate::shared::load::Load;

pub type MeetingState = Load<Page>;

/// What is being done in the meeting open.
#[derive(Clone, Copy)]
pub struct Desk {
    pub busy: RwSignal<Option<&'static str>>,
    pub failed: RwSignal<Option<String>>,
    /// Add to it: its sheet, and in it "text" or "files"; empty while choosing.
    pub add_open: RwSignal<bool>,
    pub adding: RwSignal<&'static str>,
    pub text: RwSignal<Vec<Block>>,
    pub files: Files,
    /// Its report.
    pub writing: RwSignal<bool>,
    pub report: RwSignal<Vec<Block>>,
    pub came: RwSignal<BTreeSet<String>>,
    pub came_open: RwSignal<bool>,
    pub no_words: RwSignal<bool>,
    pub saved: RwSignal<bool>,
    pub see_open: RwSignal<bool>,
    pub see: RwSignal<SeenBy>,
    pub more: RwSignal<bool>,
    pub cancel_open: RwSignal<bool>,
    /// A question for everyone being written, and what the reader answers to those asked.
    pub asking: RwSignal<bool>,
    pub question: FormBuilder,
    pub answers: Answers,
}

impl Desk {
    pub fn new() -> Self {
        Self {
            busy: RwSignal::new(None),
            failed: RwSignal::new(None),
            add_open: RwSignal::new(false),
            adding: RwSignal::new(""),
            text: RwSignal::new(Vec::new()),
            files: Files::new(),
            writing: RwSignal::new(false),
            report: RwSignal::new(Vec::new()),
            came: RwSignal::new(BTreeSet::new()),
            came_open: RwSignal::new(false),
            no_words: RwSignal::new(false),
            saved: RwSignal::new(false),
            see_open: RwSignal::new(false),
            see: RwSignal::new(SeenBy::Invited),
            more: RwSignal::new(false),
            cancel_open: RwSignal::new(false),
            asking: RwSignal::new(false),
            question: FormBuilder::for_meeting(),
            // No question of a meeting takes a file.
            answers: Answers::new(Callback::new(|_| ())),
        }
    }

    /// Another meeting, or none: nothing half done stays.
    pub fn clear(&self) {
        self.busy.set(None);
        self.failed.set(None);
        self.text.set(Vec::new());
        self.files.empty(false);
        self.report.set(Vec::new());
        self.came.set(BTreeSet::new());
        for s in [
            self.add_open,
            self.writing,
            self.came_open,
            self.no_words,
            self.saved,
            self.see_open,
            self.more,
            self.cancel_open,
            self.asking,
        ] {
            s.set(false);
        }
        self.answers.clear();
    }

    pub fn add(&self) {
        self.failed.set(None);
        self.adding.set("");
        self.add_open.set(true);
    }

    pub fn ask(&self) {
        self.add_open.set(false);
        self.failed.set(None);
        self.question.failed.set(None);
        self.question.saving.set(false);
        self.question.questions.set(Vec::new());
        self.asking.set(true);
    }

    pub fn write(&self, p: &Page) {
        self.failed.set(None);
        self.saved.set(false);
        self.no_words.set(false);
        self.report.set(p.report.clone());
        self.came.set(
            p.people
                .iter()
                .filter(|x| x.came)
                .map(|x| x.id.clone())
                .collect(),
        );
        self.came_open.set(false);
        self.writing.set(true);
    }
}

impl Default for Desk {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    /// Sends what was written or picked in Add to it.
    pub add: Callback<()>,
    pub take_off: Callback<String>,
    /// Asks the question written, and sends the reader's answer to one.
    pub ask: Callback<()>,
    pub answer: Callback<String>,
    pub report: Callback<()>,
    pub shown_to: Callback<SeenBy>,
    pub edit: Callback<Page>,
    pub cancel: Callback<()>,
    pub send_file: SendFile,
    pub open_file: Callback<TaskFile>,
}

/// "Sun 14 Dec, 18:00".
fn at(lang: Lang, p: &Page, today: Day) -> String {
    format!(
        "{}{}{}",
        day_said(lang, &p.row.day, today),
        comma(lang),
        p.row.time
    )
}

fn came_line(lang: Lang, came: usize, of: usize) -> String {
    let a = args([("n", (came as u32).into()), ("of", (of as u32).into())]);
    t(lang, "mee-came-of", Some(&a))
}

/// "Written by Meriem Kaci, Sun 14 Dec, 19:20".
fn written_by(lang: Lang, p: &Page) -> String {
    let when = p
        .report_on
        .as_deref()
        .and_then(|d| moment(lang, d))
        .unwrap_or_default();
    match &p.row.report_by {
        Some(name) => {
            let a = args([("name", name.clone().into()), ("when", when.into())]);
            t(lang, "mee-written-by", Some(&a))
        }
        None => when,
    }
}

/// The lines of the card at its top: who came once that is said, who was invited before.
fn facts(lang: Lang, p: &Page, today: Day) -> Vec<(&'static str, String)> {
    let came = p.came();
    let mut all = vec![
        ("mee-when", at(lang, p, today)),
        ("mee-where", p.row.place.clone()),
    ];
    if came > 0 {
        all.push(("mee-came", came_line(lang, came, p.people.len())));
    } else if !p.to.is_empty() && !p.row.closed {
        all.push(("mee-invited", invited_line(lang, &p.to)));
    }
    if let Some(by) = &p.called_by {
        all.push(("mee-by", by.name.clone()));
    }
    all
}

fn words(pieces: &[Piece]) -> String {
    pieces.iter().map(|p| p.t.as_str()).collect()
}

/// A formatted text as the PDF draws it.
fn paras(blocks: &[Block]) -> Vec<pdf::Para> {
    use pdf::Para;
    let mut out = Vec::new();
    for b in blocks {
        match b {
            Block::P { c } => {
                let s = words(c);
                if s.trim().is_empty() {
                    continue;
                }
                let strong = c.iter().all(|p| p.b || p.t.trim().is_empty());
                out.push(if strong {
                    Para::Strong(s)
                } else {
                    Para::Text(s)
                });
            }
            Block::Ul { items } => {
                out.extend(items.iter().map(|i| Para::Item("•".into(), words(i))));
            }
            Block::Ol { items } => {
                let one =
                    |(n, i): (usize, &Vec<Piece>)| Para::Item(format!("{}.", n + 1), words(i));
                out.extend(items.iter().enumerate().map(one));
            }
            Block::Code { t } => out.extend(t.lines().map(|l| Para::Text(l.into()))),
            Block::Table { rows } => {
                let row = |r: &Vec<Vec<Piece>>| r.iter().map(|c| words(c)).collect();
                out.push(Para::Rows(rows.iter().map(row).collect()));
            }
            Block::Picture { .. } | Block::Video { .. } | Block::Clip { .. } | Block::Unknown => {}
        }
    }
    out
}

/// The whole meeting as a document.
pub fn document(lang: Lang, p: &Page, today: Day) -> pdf::Written {
    use pdf::Para;
    let mut text = Vec::new();
    if !p.programme.is_empty() {
        text.push(Para::Head(t(lang, "mee-programme", None)));
        text.extend(paras(&p.programme));
    }
    for a in &p.added {
        text.push(Para::Small(added_by(lang, a)));
        if let Some(q) = &a.question {
            text.push(Para::Strong(q.label.get(lang.tag()).to_string()));
            let line = |(words, who): (String, Vec<String>)| {
                (!who.is_empty())
                    .then(|| Para::Item("•".into(), format!("{words}: {}", who.join(comma(lang)))))
            };
            text.extend(together(lang, q, &a.answers).into_iter().filter_map(line));
        }
        text.extend(paras(&a.body));
        let file = |f: &TaskFile| Para::Item("•".into(), f.name.clone());
        text.extend(a.files.iter().map(file));
    }
    if p.row.reported {
        text.push(Para::Head(t(lang, "mee-report", None)));
        text.push(Para::Small(written_by(lang, p)));
        text.extend(paras(&p.report));
    }
    let came: Vec<_> = p
        .people
        .iter()
        .filter(|x| x.came)
        .map(|x| x.name.clone())
        .collect();
    if !came.is_empty() {
        text.push(Para::Head(t(lang, "mee-who-came", None)));
        text.push(Para::Text(came.join(comma(lang))));
    }
    pdf::Written {
        title: p.row.title.clone(),
        line: day_said(lang, &p.row.day, today),
        facts: facts(lang, p, today)
            .into_iter()
            .map(|(k, v)| (t(lang, k, None), v))
            .collect(),
        text,
        rtl: lang == Lang::Ar,
    }
}

fn added_by(lang: Lang, a: &Added) -> String {
    let name = match &a.by {
        Some(w) => w.name.clone(),
        None => t(lang, "mee-someone", None),
    };
    t(lang, "mee-added", Some(&args([("name", name.into())])))
}

#[component]
pub fn Meeting(
    #[prop(into)] state: Signal<MeetingState>,
    desk: Desk,
    acts: Acts,
    today: Day,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(p) => Some(p.clone()),
            _ => None,
        })
    });
    let busy = move |what: &'static str| Signal::derive(move || desk.busy.get() == Some(what));
    let wrong = move |key: &'static str| move || failure(ui.lang.get(), key, desk.failed.get());

    // The page it prints and downloads as.
    let making = RwSignal::new(false);
    let unmade = RwSignal::new(false);
    let printed = RwSignal::new(Vec::<String>::new());
    let let_go = move || {
        for u in printed.try_update(std::mem::take).unwrap_or_default() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
    };
    on_cleanup(let_go);
    let draw = move |print: bool| {
        let Some(p) = page.get_untracked() else {
            return;
        };
        if making.get_untracked() {
            return;
        }
        making.set(true);
        unmade.set(false);
        let doc = document(ui.lang.get_untracked(), &p, today);
        leptos::task::spawn_local(async move {
            use crate::screens::{media_export, people, public_profile};
            let pages = pdf::written_pages(&doc).await;
            if making.try_set(false).is_some() {
                return;
            }
            let done = pages.and_then(|pages| {
                if print {
                    let urls: Option<Vec<_>> =
                        pages.iter().map(|b| public_profile::bytes_url(b)).collect();
                    let_go();
                    printed.set(urls?);
                    return Some(());
                }
                let file = media_export::made(&pdf::receipts(&pages), "application/pdf")?;
                people::save_blob(&file, &format!("{}, {}.pdf", doc.title, p.row.day));
                Some(())
            });
            unmade.set(done.is_none());
        });
    };
    let save_pdf = Callback::new(move |()| draw(false));
    let print = Callback::new(move |()| draw(true));
    let sheets_of_paper = move || {
        let urls = printed.get();
        let left = StoredValue::new(urls.len());
        // Every page has to be there before the window opens.
        let there = move |_| {
            left.update_value(|n| *n = n.saturating_sub(1));
            if left.get_value() == 0
                && let Some(w) = web_sys::window()
            {
                let _ = w.print();
            }
        };
        (!urls.is_empty()).then(|| {
            view! {
                <Portal>
                    <div class="mee-print" aria-hidden="true">
                        {urls.iter().map(|u| view! { <img src=u.clone() alt="" on:load=there /> }).collect_view()}
                    </div>
                </Portal>
            }
        })
    };

    // What it can do. The first ones are buttons, the others are behind ⋯.
    let write = Callback::new(move |()| {
        if let Some(p) = page.get_untracked() {
            desk.write(&p);
        }
    });
    let see = Callback::new(move |()| {
        if let Some(p) = page.get_untracked() {
            desk.failed.set(None);
            desk.see.set(p.seen_by);
            desk.see_open.set(true);
        }
    });
    let picked = Callback::new(move |k: String| match k.as_str() {
        "mee-see" => see.run(()),
        "mee-add" => desk.add(),
        "mee-edit-report" => write.run(()),
        "mee-pdf" => save_pdf.run(()),
        "ct-edit" => {
            if let Some(p) = page.get_untracked() {
                acts.edit.run(p);
            }
        }
        _ => {
            desk.failed.set(None);
            desk.cancel_open.set(true);
        }
    });
    let more = move || {
        let p = page.get()?;
        if p.row.closed {
            return None;
        }
        let lang = ui.lang.get();
        let part = p.takes_part() && !offline.get();
        let runs = p.runs && !offline.get();
        let reported = p.row.reported;
        let all: Vec<(String, String)> = [
            ("mee-see", runs && (phone || !reported)),
            ("mee-add", part && reported),
            ("mee-edit-report", part && reported && !phone),
            ("mee-pdf", !reported),
            ("ct-edit", runs),
            ("mee-cancel", runs && !p.over),
        ]
        .into_iter()
        .filter(|c| c.1)
        .map(|(k, _)| (k.to_string(), t(lang, k, None)))
        .collect();
        if all.is_empty() {
            return None;
        }
        let label = t(
            lang,
            "pq-more",
            Some(&args([("name", p.row.title.clone().into())])),
        );
        Some(view! {
            <span class="menu-anchor wo-more ct-more">
                <IconButton icon=Icon::More label=label on_click=Callback::new(move |_| desk.more.update(|o| *o = !*o)) />
                <ChoiceMenu title=p.row.title value=RwSignal::new(String::new()) open=desk.more
                    phone=Signal::stored(phone) options=Signal::stored(all) on_pick=picked />
            </span>
        })
    };
    // On a phone a bar, on PC beside the title.
    let buttons = move || {
        let p = page.get()?;
        if p.row.closed {
            return p.runs.then(|| view! {
                <Button label=tr("mee-open-again") kind=ButtonKind::Secondary disabled=offline busy=busy("shown")
                    on_click=Callback::new(move |()| acts.shown_to.run(SeenBy::Invited)) />
            }.into_any());
        }
        let part = p.takes_part();
        if p.row.reported {
            let pdf = view! { <Button label=tr("mee-pdf") kind=ButtonKind::Secondary busy=making on_click=save_pdf /> };
            return Some(if phone {
                view! {
                    {part.then(|| view! { <Button label=tr("mee-edit-report") kind=ButtonKind::Secondary disabled=offline on_click=write /> })}
                    {pdf}
                }
                .into_any()
            } else {
                view! {
                    {p.runs.then(|| view! { <Button label=tr("mee-see") kind=ButtonKind::Secondary disabled=offline on_click=see /> })}
                    <Button label=tr("ln-print") kind=ButtonKind::Secondary disabled=making on_click=print />
                    {pdf}
                }
                .into_any()
            });
        }
        part.then(|| view! {
            <Button label=tr("mee-add") kind=ButtonKind::Secondary disabled=offline on_click=Callback::new(move |()| desk.add()) />
            {p.begun.then(|| view! { <Button label=tr("mee-write") disabled=offline on_click=write /> })}
        }.into_any())
    };

    let card = move |p: &Page| {
        let lang = ui.lang.get();
        view! {
            <dl class="mee-facts t-label-regular">
                {facts(lang, p, today).into_iter().map(|(k, v)| view! {
                    <div><dt>{t(lang, k, None)}</dt><dd><bdi>{v}</bdi></dd></div>
                }).collect_view()}
            </dl>
        }
    };
    let added = move |a: Added, part: bool, of: usize| {
        let lang = ui.lang.get();
        let asked = a.question.clone().map(|q| {
            view! { <Asked q=q my=a.my.clone() said=a.answers.clone() part=part of=of desk=desk acts=acts offline=offline /> }
        });
        let who = added_by(lang, &a);
        let id = a.id.clone();
        view! {
            <section class="mee-added">
                <div class="mee-added-by">
                    <span class="t-label-regular">{who}</span>
                    {a.mine.then(|| view! {
                        <Button label=tr("up-remove") kind=ButtonKind::Quiet disabled=offline
                            on_click=Callback::new(move |()| acts.take_off.run(id.clone())) />
                    })}
                </div>
                {asked}
                {(!a.body.is_empty()).then(|| view! { <RichRead blocks=a.body files=None /> })}
                {(!a.files.is_empty()).then(|| view! {
                    <ListCard>
                        {a.files.into_iter().map(|f| {
                            let (name, caption) = (f.name.clone(), size(lang, f.size));
                            view! {
                                <ListRow title=name caption=caption end=RowEnd::Chevron
                                    on_click=Callback::new(move |_| acts.open_file.run(f.clone())) />
                            }
                        }).collect_view()}
                    </ListCard>
                })}
            </section>
        }
    };
    let closed = move |p: &Page| {
        let lang = ui.lang.get();
        let day = p
            .closed_on
            .as_deref()
            .map(|d| day_said(lang, d, today))
            .unwrap_or_default();
        let line = match &p.closed_by {
            Some(w) => {
                let a = args([("name", w.name.clone().into()), ("day", day.into())]);
                t(lang, "mee-closed", Some(&a))
            }
            None => t(lang, "mee-closed-nobody", None),
        };
        view! {
            <p class="mee-closed t-label-regular" role="status"><IconView icon=Icon::Alert size=18 /><span>{line}</span></p>
        }
    };
    let inside = move |p: Page| {
        let lang = ui.lang.get();
        if p.row.closed {
            return view! { {closed(&p)}{wrong("tkt-not-done")}{card(&p)} }.into_any();
        }
        let saved = desk.saved.get().then(|| {
            let n = args([("n", (p.people.len() as u32).into())]);
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(lang, "mee-saved", Some(&n))}</span>
                </p>
            }
        });
        let shown = !desk.add_open.get() && !desk.see_open.get() && !desk.cancel_open.get();
        let report = p.row.reported.then(|| {
            view! {
                <h2 class="t-headline">{tr("mee-report")}</h2>
                <p class="t-label-regular mee-quiet">{written_by(lang, &p)}</p>
                <RichRead blocks=p.report.clone() files=None />
            }
        });
        view! {
            {saved}
            {shown.then(|| wrong("tkt-not-done")())}
            {unmade.get().then(|| failure(lang, "mee-no-pdf", Some("F-500".into())))}
            {card(&p)}
            {(!p.programme.is_empty()).then(|| view! {
                <h2 class="t-headline">{tr("mee-programme")}</h2>
                <RichRead blocks=p.programme.clone() files=None />
            })}
            {p.added.iter().cloned().map(|a| added(a, p.takes_part(), p.people.len())).collect_view()}
            {report}
        }
        .into_any()
    };

    let sheets = view! {
        <AddSheet desk=desk acts=acts offline=offline />
        <Sheet open=desk.see_open title=tr("mee-see") form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <span class="ct-add-cancel">
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| desk.see_open.set(false)) />
                </span>
                <Button label=tr("mee-save") busy=busy("shown") disabled=offline
                    on_click=Callback::new(move |()| acts.shown_to.run(desk.see.get_untracked())) />
            }.into_any())>
            <div class="ct-sheet">
                <div class="list-card mee-seen" role="radiogroup" aria-label=tr("mee-see")>
                    {SeenBy::ALL.into_iter().map(|s| {
                        let on = Signal::derive(move || desk.see.get() == s);
                        let label = match s {
                            SeenBy::Invited => "mee-see-invited",
                            SeenBy::Board => "mee-see-board",
                            SeenBy::Members => "mee-see-members",
                            SeenBy::Nobody => "mee-see-nobody",
                        };
                        view! {
                            <button type="button" class="row row-button" role="radio" aria-checked=move || on.get().to_string()
                                on:click=move |_| desk.see.set(s)>
                                <span class="row-text">
                                    <span class="row-title t-body">{tr(label)}</span>
                                    {(s == SeenBy::Nobody).then(|| view! { <span class="row-caption t-caption">{tr("mee-see-nobody-body")}</span> })}
                                </span>
                                <span class="check-box ct-box" class:ct-box-on=on aria-hidden="true">
                                    {move || on.get().then(|| view! { <IconView icon=Icon::Check size=18 /> })}
                                </span>
                            </button>
                        }
                    }).collect_view()}
                </div>
                {wrong("tkt-not-done")}
            </div>
        </Sheet>
        <Sheet open=desk.cancel_open title=tr("mee-cancel-ask") body=tr("mee-cancel-body") form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("mee-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |()| desk.cancel_open.set(false)) />
                <Button label=tr("mee-cancel") kind=ButtonKind::Destructive busy=busy("cancel") disabled=offline on_click=acts.cancel />
            }.into_any())>
            {wrong("tkt-not-done")}
        </Sheet>
    };

    let not_there = move || {
        match state.with(|s| match s {
        Load::Loading => Some(None),
        Load::Error(c) => Some(Some(c.clone())),
        Load::Ready(_) => None,
    })? {
        None => Some(
            view! {
                <div class="tkt-loading" role="status" aria-label=tr("mee-one-loading")>
                    <SkeletonCard />{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
        ),
        // Gone, or not theirs to see: the same words, so nothing is given away.
        Some(code) if code == "W-404" || code == "A-403" => Some(
            view! {
                <StateBlock icon=Icon::List title=tr("mee-gone") body=tr("mee-gone-body")
                    action=Box::new(move || view! {
                        <Button label=tr("mee-gone-back") kind=ButtonKind::Secondary on_click=acts.back />
                    }.into_any()) />
            }
            .into_any(),
        ),
        Some(code) => Some(not_loaded(ui.lang.get(), "mee-one-error", code, acts.retry)),
    }
    };
    let title = move || page.with(|p| p.as_ref().map(|p| p.row.title.clone()));
    let read = move || view! { {not_there}{move || page.get().map(inside)} };
    let writing = move || desk.writing.get() || desk.asking.get();
    let the_report = move || {
        if desk.asking.get() {
            return view! {
                <FormQuestionEditor form=desk.question at=None phone=phone on_save=acts.ask
                    on_back=Callback::new(move |()| desk.asking.set(false)) />
            }
            .into_any();
        }
        view! { <Report page=page desk=desk acts=acts phone=phone today=today offline=offline /> }
            .into_any()
    };
    if phone {
        return view! {
            <Show when=writing fallback=move || view! {
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                    {more}
                </div>
                <div class="ct-page mee-page">
                    {move || title().map(|s| view! { <h1 class="t-large-title" dir="auto">{s}</h1> })}
                    {read()}
                </div>
                {move || buttons().map(|b| view! { <div class="ct-form-bar mee-bar">{b}</div> })}
            }>{the_report()}</Show>
            {sheets}
        }
        .into_any();
    }
    view! {
        <Show when=writing fallback=move || view! {
            <div class="mee-pane">
                <div class="mee-top">
                    {move || title().map(|s| view! { <h2 class="t-title" dir="auto">{s}</h2> })}
                    <div class="mee-acts">{buttons}{more}</div>
                </div>
                {read()}
            </div>
        }>{the_report()}</Show>
        {sheets}
        {sheets_of_paper}
    }
    .into_any()
}

/// What was answered, together: each answer with who gave it, those to pick in their order
/// and with nobody too, the others the first first.
fn together(lang: Lang, q: &FormQuestion, said: &[Answer]) -> Vec<(String, Vec<String>)> {
    if let Some(picks) = picks(lang, q) {
        return picks
            .into_iter()
            .map(|(value, word)| {
                let is = |v: &Value| match v {
                    Value::String(s) => *s == value,
                    Value::Number(n) => n.to_string() == value,
                    _ => false,
                };
                let who = said
                    .iter()
                    .filter(|a| match &a.answer {
                        Value::Array(l) => l.iter().any(is),
                        v => is(v),
                    })
                    .map(|a| a.name.clone())
                    .collect();
                (word, who)
            })
            .collect();
    }
    said.iter()
        .filter_map(|a| {
            let words = answer_words(lang, q, Some(&a.answer), &HashMap::new())?;
            Some((words, vec![a.name.clone()]))
        })
        .collect()
}

/// A question asked: the reader's answer, how many answered, and what everyone said.
#[component]
fn Asked(
    q: FormQuestion,
    my: Option<Value>,
    said: Vec<Answer>,
    /// The reader answers; the others only read.
    part: bool,
    /// How many were invited.
    of: usize,
    desk: Desk,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let id = StoredValue::new(q.id.clone());
    if let Some(v) = my.clone() {
        // What is being changed stays as it is.
        desk.answers.values.update_untracked(|m| {
            m.entry(id.get_value()).or_insert(v);
        });
    }
    let field = part.then(|| {
        let was = StoredValue::new(my.clone());
        let same = Signal::derive(move || {
            desk.answers.values.with(|m| {
                let now = id.with_value(|id| m.get(id).cloned());
                was.with_value(|was| {
                    now == *was || (is_empty(now.as_ref()) && is_empty(was.as_ref()))
                })
            })
        });
        let busy = Signal::derive(move || desk.busy.with(|b| *b == Some("answer")) && !same.get());
        let label = if my.is_some() {
            "mee-answer-change"
        } else {
            "mee-answer-send"
        };
        view! {
            <ApplyQuestions questions=vec![q.clone()] answers=desk.answers />
            <div class="mee-answer">
                <Button label=tr(label) kind=ButtonKind::Secondary busy=busy
                    disabled=Signal::derive(move || same.get() || offline.get())
                    on_click=Callback::new(move |()| acts.answer.run(id.get_value())) />
            </div>
        }
    });
    let lang = ui.lang.get_untracked();
    // Without a field, the question alone.
    let title = (!part).then(|| {
        view! { <h3 class="t-body-strong mee-asked" dir="auto">{q.label.get(lang.tag()).to_string()}</h3> }
    });
    let n = said.len();
    let answered = args([("n", (n as u32).into()), ("all", (of.max(n) as u32).into())]);
    let picked = picks(lang, &q).is_some();
    let rows = (n > 0).then(|| {
        view! {
            <ListCard>
                {together(lang, &q, &said).into_iter().map(|(words, who)| {
                    let end = if picked {
                        RowEnd::Value(Signal::stored(who.len().to_string()))
                    } else {
                        RowEnd::Nothing
                    };
                    view! { <ListRow title=words caption=who.join(comma(lang)) end=end /> }
                }).collect_view()}
            </ListCard>
        }
    });
    view! {
        <div class="mee-question">
            {title}
            {field}
            <p class="t-label-regular mee-quiet">{t(lang, "fa-answered", Some(&answered))}</p>
            {rows}
        </div>
    }
}

/// Add to it: what, then the words or the files.
#[component]
fn AddSheet(desk: Desk, acts: Acts, #[prop(into)] offline: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let (pictures, any) = (
        NodeRef::<leptos::html::Input>::new(),
        NodeRef::<leptos::html::Input>::new(),
    );
    let take = move |input: NodeRef<leptos::html::Input>| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        if let Some(l) = i.files() {
            for f in (0..l.length()).filter_map(|n| l.get(n)) {
                desk.files.add(f, acts.send_file);
                desk.adding.set("files");
            }
        }
        // The same file can be picked again.
        i.set_value("");
    };
    let press = move |input: NodeRef<leptos::html::Input>| {
        Callback::new(move |()| {
            if let Some(i) = input.get_untracked() {
                i.click();
            }
        })
    };
    let choosing = move || desk.adding.get().is_empty();
    let sending = Signal::derive(move || desk.busy.get() == Some("add"));
    let nothing = Signal::derive(move || {
        offline.get()
            || match desk.adding.get() {
                "text" => desk
                    .text
                    .with(|b| wameedh_supa::text::ready(b.clone()).is_empty()),
                _ => {
                    desk.files.going() || desk.files.failed() || desk.files.list.with(Vec::is_empty)
                }
            }
    });
    let body = move || {
        if choosing() {
            return view! {
                <ListCard>
                    <ListRow title=tr("mee-text") caption=tr("mee-text-body") end=RowEnd::Chevron
                        on_click=Callback::new(move |()| desk.adding.set("text")) />
                    <ListRow title=tr("mee-picture") end=RowEnd::Chevron on_click=press(pictures) />
                    <ListRow title=tr("mee-file") end=RowEnd::Chevron on_click=press(any) />
                    <ListRow title=tr("mee-question") caption=tr("mee-question-body") end=RowEnd::Chevron
                        on_click=Callback::new(move |()| desk.ask()) />
                </ListCard>
            }
            .into_any();
        }
        let inside = if desk.adding.get() == "text" {
            view! { <RichText label=tr("mee-text") value=desk.text disabled=sending files=None /> }
                .into_any()
        } else {
            view! {
                <FileRows files=desk.files />
                <FileNote files=desk.files on_send=acts.send_file />
                <Button label=tr("tkt-add-file") kind=ButtonKind::Quiet on_click=press(any) />
            }
            .into_any()
        };
        view! {
            {inside}
            {move || failure(ui.lang.get(), "mee-not-added", desk.failed.get())}
        }
        .into_any()
    };
    view! {
        <Sheet open=desk.add_open title=tr("mee-add-title") form=true wide=true
            actions=Box::new(move || view! {
                {move || (!choosing()).then(|| view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| desk.add_open.set(false)) />
                    <Button label=tr("ct-add") busy=sending disabled=nothing on_click=acts.add />
                })}
            }.into_any())>
            <div class="ct-sheet mee-adding">
                <input type="file" hidden multiple accept="image/*" node_ref=pictures on:change=move |_| take(pictures) />
                <input type="file" hidden multiple node_ref=any on:change=move |_| take(any) />
                {body}
            </div>
        </Sheet>
    }
}

/// Its report, and who came.
#[component]
fn Report(
    page: Memo<Option<Page>>,
    desk: Desk,
    acts: Acts,
    phone: bool,
    today: Day,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let saving = Signal::derive(move || desk.busy.get() == Some("report"));
    let came = Signal::derive(move || {
        let lang = ui.lang.get();
        let of = page.with(|p| p.as_ref().map_or(0, |p| p.people.len()));
        match desk.came.with(BTreeSet::len) {
            0 => t(lang, "mee-nobody-ticked", None),
            n => came_line(lang, n, of),
        }
    });
    let people = move || {
        let all = page.get().map(|p| p.people).unwrap_or_default();
        view! {
            <ListCard>
                {all.into_iter().map(|x| {
                    let id = StoredValue::new(x.id);
                    let name = x.name.clone();
                    let on = RwSignal::new(desk.came.with_untracked(|c| c.contains(&id.get_value())));
                    Effect::new(move |_| {
                        let is = on.get();
                        desk.came.update(|c| { if is { c.insert(id.get_value()); } else { c.remove(&id.get_value()); } });
                    });
                    view! {
                        <div class="row mee-tick">
                            <span class="row-text t-body" aria-hidden="true"><bdi>{name}</bdi></span>
                            <Checkbox checked=on label=x.name />
                        </div>
                    }
                }).collect_view()}
            </ListCard>
        }
    };
    let of = move || {
        let lang = ui.lang.get();
        page.get().map(|p| {
            format!(
                "{}{}{}",
                p.row.title,
                comma(lang),
                day_said(lang, &p.row.day, today)
            )
        })
    };
    let fields = move || {
        view! {
            <p class="t-label-regular mee-quiet"><bdi>{of}</bdi></p>
            {move || failure(ui.lang.get(), "mee-report-not-saved", desk.failed.get())}
            <div class:mee-missing=desk.no_words>
                <RichText label=tr("mee-said") value=desk.report disabled=saving files=None />
                {move || desk.no_words.get().then(|| view! { <p class="t-caption mee-wrong" role="alert">{tr("mee-no-words")}</p> })}
            </div>
            <ListCard>
                <ListRow title=tr("mee-who-came") caption=came end=RowEnd::Chevron
                    on_click=Callback::new(move |()| desk.came_open.set(true)) />
            </ListCard>
        }
    };
    let ticking = move || desk.came_open.get();
    let back = Callback::new(move |()| {
        if desk.came_open.get_untracked() {
            desk.came_open.set(false);
        } else {
            desk.failed.set(None);
            desk.writing.set(false);
        }
    });
    let save = Callback::new(move |()| {
        let empty = desk
            .report
            .with_untracked(|b| wameedh_supa::text::ready(b.clone()).is_empty());
        desk.no_words.set(empty);
        if !empty {
            acts.report.run(());
        }
    });
    let head = move || {
        let key = if ticking() {
            "mee-who-came"
        } else {
            "mee-report"
        };
        t(ui.lang.get(), key, None)
    };
    let button = move || {
        if ticking() {
            view! { <Button label=tr("mee-done") on_click=back /> }.into_any()
        } else {
            view! { <Button label=tr("mee-save-report") busy=saving disabled=offline on_click=save /> }.into_any()
        }
    };
    let body = view! { <Show when=ticking fallback=fields>{people()}</Show> };
    if phone {
        return view! {
            <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></div>
            <div class="ct-page mee-page"><h1 class="t-large-title">{head}</h1><div class="mee-fields">{body}</div></div>
            <div class="ct-form-bar">{button}</div>
        }
        .into_any();
    }
    view! {
        <div class="mee-pane mee-form">
            <div class="mee-top"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /><h2 class="t-title">{head}</h2></div>
            <div class="mee-fields">{body}</div>
            <div class="mee-end">{button}</div>
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::meetings::Invited;
    use wameedh_supa::tasks::Who;

    fn piece(t: &str, b: bool) -> Piece {
        Piece {
            t: t.into(),
            b,
            ..Piece::default()
        }
    }

    #[test]
    fn answers_together() {
        // Without the marks that keep each word's own direction.
        let plain = |l: Vec<(String, Vec<String>)>| {
            l.into_iter()
                .map(|(w, who)| (w.replace(['\u{2068}', '\u{2069}'], ""), who))
                .collect::<Vec<_>>()
        };
        let q: FormQuestion = serde_json::from_value(serde_json::json!({
            "kind": "checkboxes", "label": { "en": "Which days?" },
            "settings": { "choices": [{ "value": "c1", "en": "Sat" }, { "value": "c2", "en": "Sun" }] }
        }))
        .unwrap();
        let say = |name: &str, answer: Value| Answer {
            name: name.into(),
            answer,
        };
        let said = [
            say("Amina", serde_json::json!(["c2"])),
            say("Yanis", serde_json::json!(["c2", "c1"])),
        ];
        assert_eq!(
            plain(together(Lang::En, &q, &said)),
            [
                ("Sat".to_string(), vec!["Yanis".to_string()]),
                (
                    "Sun".to_string(),
                    vec!["Amina".to_string(), "Yanis".to_string()]
                )
            ]
        );
        let open = FormQuestion {
            kind: "short".into(),
            ..FormQuestion::default()
        };
        let said = [say("Amina", "The bus".into())];
        assert_eq!(
            plain(together(Lang::En, &open, &said)),
            [("The bus".to_string(), vec!["Amina".to_string()])]
        );
    }

    #[test]
    fn a_meeting_as_a_document() {
        let mut p = Page {
            called_by: Some(Who {
                id: "u".into(),
                name: "Meriem".into(),
            }),
            programme: vec![Block::Ol {
                items: vec![vec![piece("Budget", false)], vec![piece("Rules", false)]],
            }],
            people: vec![Invited {
                id: "u".into(),
                name: "Meriem".into(),
                came: true,
            }],
            report: vec![
                Block::P {
                    c: vec![piece("Decided", true)],
                },
                Block::P { c: vec![] },
            ],
            ..Page::default()
        };
        p.row.title = "Board meeting".into();
        p.row.day = "2026-12-14".into();
        p.row.time = "18:00".into();
        let today = Day::parse("2026-12-16").unwrap();
        let d = document(Lang::En, &p, today);
        assert_eq!(d.facts[0].1, "Mon 14 Dec, 18:00");
        assert!(
            d.text
                .contains(&pdf::Para::Item("2.".into(), "Rules".into()))
        );
        // No report was saved: none is printed.
        assert!(!d.text.contains(&pdf::Para::Strong("Decided".into())));
        p.row.reported = true;
        let d = document(Lang::En, &p, today);
        assert!(d.text.contains(&pdf::Para::Strong("Decided".into())));
    }
}
