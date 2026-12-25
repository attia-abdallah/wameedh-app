//! P7.07 Official papers (PC 292:41572, phone 292:41342, and the states beside them in
//! 292:41338): what the club handed to the administration and how long each has waited, and
//! the papers only kept for the next boards. PC: the list with the picked one beside it;
//! phone: the list, and the picked one as a page. The ⋯ beside Add has Export.
//!
//! Adding a paper and changing one are in `paper_form`, its scans in `paper_scans`, and what
//! its buttons open in `paper_sheets` (P7.08).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::contacts::{Part, PartKind};
use wameedh_supa::papers::{Paper, Papers as Book, Scan, Status, Step};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::pdf;
use crate::screens::contact_page::{said_part, value};
use crate::screens::contacts::{Avatar, capital, day, joined, not_loaded, offline_line, whole};
use crate::screens::page_camera::Camera;
use crate::screens::paper_form::PaperForm;
use crate::screens::paper_scans::{ScanRow, Shots};
use crate::screens::paper_sheets::{Acts, Doing, PaperMore, PaperSheets, PdfLine};
use crate::screens::past_years::years_label;
use crate::screens::people::title_name;
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;

pub type PapersState = Load<Book>;

/// What the list shows; it stays while another page is open.
#[derive(Clone, Copy)]
pub struct Look {
    /// The kept ones, not the followed ones.
    pub kept: RwSignal<bool>,
    /// The year it starts, "2026" for 2026–2027.
    pub year: RwSignal<String>,
    pub picked: RwSignal<Option<String>>,
}

impl Look {
    pub fn new(today: Day) -> Self {
        Self {
            kept: RwSignal::new(false),
            year: RwSignal::new(year_of(today).to_string()),
            picked: RwSignal::new(None),
        }
    }
    pub fn clear(&self, today: Day) {
        self.kept.set(false);
        self.year.set(year_of(today).to_string());
        self.picked.set(None);
    }
    /// Opens this one with the list it is in.
    pub fn land(&self, book: &Book, id: &str) {
        if let Some(p) = book.papers.iter().find(|p| p.id == id) {
            self.kept.set(p.status.is_none());
            if let Some(d) = Day::parse(&p.day) {
                self.year.set(year_of(d).to_string());
            }
        }
        self.picked.set(Some(id.into()));
    }
}

/// The university year a day is in, September to August.
fn year_of(d: Day) -> i32 {
    if d.month >= 9 { d.year } else { d.year - 1 }
}

/// The years there are papers in and this one, the latest first.
fn years(book: &Book, today: Day) -> Vec<i32> {
    let mut all: Vec<_> = book
        .papers
        .iter()
        .filter_map(|p| Day::parse(&p.day))
        .chain([today])
        .map(year_of)
        .collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    all.dedup();
    all
}

fn shown(book: &Book, kept: bool, year: &str) -> Vec<Paper> {
    book.papers
        .iter()
        .filter(|p| p.status.is_none() == kept)
        .filter(|p| Day::parse(&p.day).is_none_or(|d| year_of(d).to_string() == year))
        .cloned()
        .collect()
}

/// "To the head of security": who it went to, inside a sentence. The article joins it in
/// English and French.
fn to_whom(lang: Lang, who: &str) -> String {
    let (start, rest) = match lang {
        Lang::En => match who.strip_prefix("The ") {
            Some(rest) => ("To the ", rest),
            None => ("To ", who),
        },
        Lang::Fr => [
            ("Le ", "Au "),
            ("La ", "À la "),
            ("Les ", "Aux "),
            ("L’", "À l’"),
            ("L'", "À l’"),
        ]
        .into_iter()
        .find_map(|(a, b)| Some((b, who.strip_prefix(a)?)))
        .unwrap_or(("À ", who)),
        Lang::Ar => ("إلى ", who),
    };
    // Typed in another alphabet, it keeps its own order.
    format!("{start}\u{2068}{rest}\u{2069}")
}

fn with(lang: Lang, key: &str, name: &'static str, v: impl Into<String>) -> String {
    let mut a = FluentArgs::new();
    a.set(name, v.into());
    t(lang, key, Some(&a))
}

/// Under the title in the list.
fn line(lang: Lang, p: &Paper, this_year: i32) -> String {
    let on = day(lang, &p.day, this_year);
    if p.status.is_none() {
        return with(lang, "of-kept-line", "day", on);
    }
    let sent = with(lang, "of-sent-line", "day", on);
    match &p.recipient {
        Some(who) => [to_whom(lang, who), sent].sentences(),
        None => sent,
    }
}

fn status_word(lang: Lang, s: Status) -> String {
    let key = match s {
        Status::Waiting => "of-waiting",
        Status::Accepted => "of-accepted",
        Status::Refused => "of-refused",
    };
    t(lang, key, None)
}

/// "Waiting 13 days"; the day it is handed in, only "Waiting".
fn status_line(lang: Lang, p: &Paper, today: Day) -> Option<String> {
    let s = p.status?;
    let n = Day::parse(&p.day).map_or(0, |d| today.days_since(d));
    Some(if s == Status::Waiting && n > 0 {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, "of-waiting-days", Some(&a))
    } else {
        status_word(lang, s)
    })
}

/// "Lina Saadi, Secretary", with the title they held then.
fn who(lang: Lang, p: &Paper) -> Option<String> {
    let title = p
        .title_name
        .as_deref()
        .map(|n| title_name(lang, p.title_builtin.as_deref(), n));
    Some(joined(lang, &[Some(p.by.as_deref()?), title.as_deref()]))
}

/// Who wrote it and when, and what.
fn told(lang: Lang, u: &Step, this_year: i32) -> (String, String) {
    let on = day(lang, &u.on, this_year);
    let head = joined(lang, &[u.by.as_deref(), Some(on.as_str()), Some(&u.at)]);
    let body = match (&u.body, u.status) {
        (Some(b), _) => b.clone(),
        (None, Some(s)) => status_word(lang, s),
        (None, None) => String::new(),
    };
    (head, body)
}

/// What can be ticked in the export of the followed papers, and of the kept ones; the paper
/// is always there.
const FOLLOWED_PARTS: [&str; 5] = ["of-to", "of-sent", "of-status", "of-sent-by", "of-happened"];
const KEPT_PARTS: [&str; 2] = ["of-kept-on", "of-kept-by"];

fn table(c: &Chosen, kept: bool, year: &str, rows: &[&Paper], today: Day) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let lang = c.lang;
    let on = |p: &Paper| match c.pdf {
        true => day(lang, &p.day, today.year),
        false => p.day.clone(),
    };
    let by = |p: &Paper| who(lang, p).unwrap_or_default();
    let status = |p: &Paper| status_line(lang, p, today).unwrap_or_default();
    let happened = |p: &Paper| {
        let all = p.updates.iter().map(|u| {
            let (head, body) = told(lang, u, today.year);
            format!("{head}: {body}")
        });
        all.collect::<Vec<_>>().join("\n")
    };
    let years = year.parse().map(years_label).ok();
    let view = t(lang, if kept { "of-kept" } else { "of-followed" }, None);
    let line = joined(lang, &[Some(view.as_str()), years.as_deref()]);
    if kept {
        let columns: [Column<Paper>; 3] = [
            ("of-h-title", 2.4, Name, &|p| p.title.clone()),
            ("of-kept-on", 1.0, Plain, &on),
            ("of-kept-by", 1.4, Plain, &by),
        ];
        return list_table(c, "tool-papers", line, "of-h-title", rows, &columns);
    }
    let columns: [Column<Paper>; 6] = [
        ("of-h-title", 2.4, Name, &|p| p.title.clone()),
        ("of-to", 1.6, Plain, &|p| {
            p.recipient.clone().unwrap_or_default()
        }),
        ("of-sent", 1.0, Plain, &on),
        ("of-status", 1.2, Plain, &status),
        ("of-sent-by", 1.4, Plain, &by),
        ("of-happened", 2.6, Plain, &happened),
    ];
    list_table(c, "tool-papers", line, "of-h-title", rows, &columns)
}

/// The paper itself, beside the list on PC or as a page on a phone.
#[component]
fn PaperBody(
    paper: Paper,
    today: Day,
    #[prop(into)] offline: Signal<bool>,
    /// On a phone the ⋯ is in the bar above and updating the status in one below (292:43052).
    phone: bool,
    doing: Doing,
    acts: Acts,
    shots: Shots,
    /// It can be changed.
    edit: bool,
    #[prop(optional)] options_open: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let w = move |k: &'static str| t(lang, k, None);
    let p = paper;
    let on = capital(&day(lang, &p.day, today.year));

    let update = {
        let p = p.clone();
        Callback::new(move |_: ()| {
            if !offline.get_untracked() {
                doing.update(&p);
            }
        })
    };
    let actions = (edit && !phone).then(|| {
        let button = |k: &'static str, go: Callback<()>| {
            view! { <Button label=w(k) kind=ButtonKind::Secondary disabled=offline on_click=go /> }
        };
        let remind = {
            let p = p.clone();
            Callback::new(move |_: ()| {
                doing.remind(lang, &p, acts.me.get_untracked().as_deref(), today.year)
            })
        };
        view! {
            <div class="ct-actions of-actions">
                {(p.status == Some(Status::Waiting)).then(|| button("of-remind", remind))}
                {p.status.map(|_| button("of-update", update))}
                <PaperMore paper=p.clone() phone=phone doing=doing acts=acts this_year=today.year
                    offline=offline start=options_open />
            </div>
        }
    });

    let mut rows = Vec::new();
    let by = who(lang, &p);
    if let Some(s) = p.status {
        rows.extend(p.recipient.clone().map(|r| value(w("of-to"), r)));
        rows.extend(by.map(|b| value(w("of-sent-by"), b)));
        rows.push(value(w("of-sent"), on));
        let word = status_word(lang, s);
        rows.push(if edit {
            view! { <ListRow title=w("of-status") caption=word end=RowEnd::Chevron on_click=update /> }
                .into_any()
        } else {
            value(w("of-status"), word)
        });
    } else {
        rows.extend(by.map(|b| value(w("of-kept-by"), b)));
        rows.push(value(w("of-kept-on"), on));
    }
    rows.extend(p.parts.iter().map(|x| said_part(lang, x)));

    let on_open = Callback::new(move |(all, i)| doing.viewer.show(all, i));
    let scans = |all: &[Scan]| {
        let all = all.to_vec();
        (!all.is_empty()).then(|| {
            view! { <ScanRow scans=all shots=shots offline=offline on_open=on_open /> }
        })
    };

    let happened = (!p.updates.is_empty()).then(|| {
        let all = p
            .updates
            .iter()
            .map(|u| {
                let (head, body) = told(lang, u, today.year);
                view! {
                    <li class="ct-one-note">
                        <Avatar name=u.by.clone().unwrap_or_default() class="ct-avatar-small" />
                        <div>
                            <p class="ct-note-by t-caption">{head}</p>
                            {(!body.is_empty()).then(|| view! { <p class="t-body" dir="auto">{body}</p> })}
                            {scans(&u.scans)}
                        </div>
                    </li>
                }
            })
            .collect_view();
        view! {
            <h3 class="ct-label t-label">{w("of-happened")}</h3>
            <ul class="ct-notes">{all}</ul>
        }
    });

    view! {
        <div class="ct-pane">
            {actions}
            <PdfLine doing=doing id=p.id.clone() />
            <h2 class="t-title" dir="auto">{p.title.clone()}</h2>
            {scans(&p.scans)}
            <ListCard>{rows}</ListCard>
            {happened}
        </div>
    }
}

/// One in the list.
#[component]
fn PaperRow(
    paper: Paper,
    today: Day,
    #[prop(into)] on: Signal<bool>,
    on_open: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let under = line(lang, &paper, today.year);
    let waiting = paper.status == Some(Status::Waiting);
    let end = status_line(lang, &paper, today).map(|s| {
        view! { <span class="of-status t-label-regular" class:of-waiting=waiting>{s}</span> }
    });
    let id = paper.id;
    view! {
        <button type="button" class="ct-row" class:ct-row-on=move || on.get()
            aria-current=move || on.get().then_some("true")
            on:click=move |_| on_open.run(id.clone())>
            <span class="row-text">
                <span class="ct-row-name t-body-strong"><bdi>{paper.title}</bdi></span>
                <span class="ct-row-line t-caption">{under}</span>
            </span>
            {end}
        </button>
    }
}

#[component]
pub fn OfficialPapers(
    #[prop(into)] state: Signal<PapersState>,
    look: Look,
    today: Day,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// When the shown copy was read, "09:40"; none when it is from now.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    doing: Doing,
    acts: Acts,
    shots: Shots,
    /// The options open (debug page only), or a paper's.
    #[prop(optional)]
    options_open: bool,
    #[prop(optional)] paper_options_open: bool,
    #[prop(optional_no_strip)] camera_start: Option<Camera>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let Look { kept, year, picked } = look;
    let options = RwSignal::new(options_open);
    let form = doing.form;

    let book = Memo::new(move |_| match state.get() {
        PapersState::Ready(b) => Some(b),
        _ => None,
    });
    let rows = Memo::new(move |_| {
        book.with(|b| {
            b.as_ref()
                .map(|b| shown(b, kept.get(), &year.get()))
                .unwrap_or_default()
        })
    });
    let edits = Memo::new(move |_| book.with(|b| b.as_ref().is_none_or(|b| b.edit)));
    let blocked = move || matches!(state.get(), PapersState::Error(c) if c == "A-403");
    let add = Callback::new(move |_: ()| form.add(kept.get_untracked(), today));
    // The form has its own Save: one primary at a time.
    let can_add = move || edits.get() && !blocked() && !form.open.get();

    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![("export".to_string(), t(lang, "xp-export", None))]
    });
    let followed_form = ExportForm::new("papers", &FOLLOWED_PARTS).without(&["of-happened"]);
    let kept_form = ExportForm::new("papers-kept", &KEPT_PARTS);
    let choose = Callback::new(move |_: String| {
        let form = if kept.get_untracked() {
            kept_form
        } else {
            followed_form
        };
        form.start(String::new());
    });
    let export_of = move |of_kept: bool, form: ExportForm| {
        let listed = Signal::derive(move || {
            if kept.get() == of_kept {
                rows.get()
            } else {
                Vec::new()
            }
        });
        let row = move |lang: Lang, p: &Paper| {
            let on = day(lang, &p.day, today.year);
            ExportRow {
                id: p.id.clone(),
                title: p.title.clone(),
                line: joined(lang, &[p.recipient.as_deref(), Some(on.as_str())]),
            }
        };
        export_list(form, listed, "xp-papers", row, move |c, rows| {
            table(c, of_kept, &year.get_untracked(), rows, today)
        })
    };
    let more = move || {
        let any = Memo::new(move |_| !rows.with(Vec::is_empty));
        view! {
            <Show when=move || any.get()>
                <span class="menu-anchor wo-more ct-more">
                    <IconButton icon=Icon::More label=tr("of-options")
                        on_click=Callback::new(move |_| options.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("tool-papers") value=RwSignal::new(String::new()) open=options
                        phone=Signal::stored(phone) options=choices on_pick=choose />
                </span>
            </Show>
        }
    };
    let views = move || {
        let view = move |k: bool, label: &'static str| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (kept.get() == k).to_string()
                    on:click=move |_| if kept.get_untracked() != k { kept.set(k); picked.set(None); }>{tr(label)}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("tool-papers")>
                {view(false, "of-followed")}
                {view(true, "of-kept")}
            </div>
        }
    };
    let offline_note = move || {
        offline
            .get()
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };

    let open_row = Callback::new(move |id: String| {
        // On PC the picked one again closes the pane.
        // With the form open it comes back.
        let again = !phone
            && !form.open.get_untracked()
            && picked.with_untracked(|p| p.as_ref() == Some(&id));
        form.open.set(false);
        picked.set((!again).then_some(id));
    });
    let year_options = Signal::derive(move || {
        let all = book.with(|b| b.as_ref().map(|b| years(b, today)).unwrap_or_default());
        all.into_iter()
            .map(|y| SelectOption {
                value: y.to_string(),
                label: years_label(y),
            })
            .collect::<Vec<_>>()
    });
    let empty = move || {
        let (title, body) = match kept.get() {
            true => ("of-none-kept", "of-none-kept-body"),
            false => ("of-none", "of-none-body"),
        };
        // How to begin is for whoever can.
        let body = if edits.get() {
            t(ui.lang.get(), body, None)
        } else {
            String::new()
        };
        view! {
            <StateBlock icon=Icon::Workshop title=tr(title) body=body
                action=Box::new(move || (move || can_add().then(|| view! {
                    <Button label=tr("ct-add") kind=ButtonKind::Secondary disabled=offline on_click=add />
                })).into_any()) />
        }
    };
    let ready = Memo::new(move |_| book.with(Option::is_some));
    let list = move || {
        let lang = ui.lang.get();
        if ready.get() {
            return view! {
                <Select label=tr("of-year") options=year_options value=year />
                <Show when=move || book.with(|b| b.as_ref().is_some_and(|b| b.limited))>
                    <p class="ct-limited t-caption">{tr("of-limited")}</p>
                </Show>
                <Show when=move || !rows.with(Vec::is_empty) fallback=empty>
                    <div class="ct-rows">
                        {move || rows.get().into_iter().map(|p| {
                            let id = p.id.clone();
                            let on = Signal::derive(move || !phone && (!form.open.get() || form.changes(&id)) && picked.with(|x| x.as_ref() == Some(&id)));
                            view! { <PaperRow paper=p today=today on=on on_open=open_row /> }
                        }).collect_view()}
                    </div>
                </Show>
            }
            .into_any();
        }
        match state.get() {
            PapersState::Error(c) if c == "A-403" => view! {
                <StateBlock icon=Icon::Lock title=tr("of-blocked") body=whole(&t(lang, "people-blocked-body", None)) />
            }
            .into_any(),
            PapersState::Error(code) => not_loaded(lang, "of-error", code, on_retry),
            _ => view! {
                <div class="ct-loading" role="status" aria-label=tr("of-loading")>
                    {(0..if phone { 6 } else { 7 }).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
        }
    };

    // The picked one, or that it isn't there; nothing while the papers are read.
    let open_one = Memo::new(move |_| {
        let id = picked.get()?;
        book.with(|b| Some(b.as_ref()?.papers.iter().find(|p| p.id == id).cloned()))
    });
    let one = move |p: Option<Paper>| {
        let Some(p) = p else {
            let body = whole(&t(ui.lang.get(), "of-gone-body", None));
            return view! {
                <div class="ct-gone">
                    <StateBlock icon=Icon::Workshop title=tr("of-gone") body=body
                        action=Box::new(move || view! {
                            <Button label=tr("ct-back") kind=ButtonKind::Secondary
                                on_click=Callback::new(move |_| picked.set(None)) />
                        }.into_any()) />
                </div>
            }
            .into_any();
        };
        view! {
            <PaperBody paper=p today=today offline=offline phone=phone doing=doing acts=acts shots=shots
                edit=edits.get() options_open=paper_options_open />
        }
        .into_any()
    };
    let the_form = move || {
        view! {
            <PaperForm form=form phone=phone offline=offline shots=shots on_save=acts.on_save
                on_send=acts.on_send camera_start=camera_start />
        }
    };
    let sheets = move || {
        view! {
            <PaperSheets doing=doing acts=acts shots=shots phone=phone offline=offline />
            {export_of(false, followed_form)}
            {export_of(true, kept_form)}
        }
    };

    // The one open and what can be done to it, for a phone's bars.
    let opened = move || open_one.get()?.filter(|_| edits.get());

    if phone {
        return view! {
            <div class="ct of ct-phone">
                {move || {
                    ui.lang.track();
                    if form.open.get() {
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| form.open.set(false)) />
                            </div>
                            <div class="ct-page">{the_form()}</div>
                        }
                        .into_any();
                    }
                    if picked.with(Option::is_some) {
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| picked.set(None)) />
                                {move || opened().map(|p| view! {
                                    <PaperMore paper=p phone=true doing=doing acts=acts this_year=today.year
                                        offline=offline start=paper_options_open />
                                })}
                            </div>
                            <div class="ct-page">
                                {offline_note}
                                {move || match open_one.get() {
                                    Some(p) => one(p),
                                    None => list().into_any(),
                                }}
                                {move || opened().filter(|p| p.status.is_some()).map(|p| view! {
                                    <div class="ct-form-bar">
                                        <Button label=tr("of-update") disabled=offline
                                            on_click=Callback::new(move |_| doing.update(&p)) />
                                    </div>
                                })}
                            </div>
                        }
                        .into_any();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            <span class="ct-nav-end">
                                {move || can_add().then(|| view! {
                                    <Button label=tr("ct-add") kind=ButtonKind::Quiet disabled=offline on_click=add />
                                })}
                                {more}
                            </span>
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{tr("tool-papers")}</h1>
                            {offline_note}
                            <Show when=move || !blocked()>{views}</Show>
                            {list}
                        </div>
                    }
                    .into_any()
                }}
                {sheets()}
            </div>
        }
        .into_any();
    }
    let pane = move || {
        ui.lang.track();
        if form.open.get() {
            return Some(view! { <Inspector>{the_form()}</Inspector> }.into_any());
        }
        if matches!(state.get(), PapersState::Loading) {
            return Some(
                view! { <Inspector><div class="ct-pane"><SkeletonCard /></div></Inspector> }
                    .into_any(),
            );
        }
        match open_one.get()? {
            // One of another year has no row to be beside.
            Some(p) if !rows.with(|r| r.iter().any(|x| x.id == p.id)) => None,
            p => Some(
                view! { <Inspector><PanelClose on_close=Callback::new(move |_| picked.set(None)) /> {one(p)}</Inspector> }
                    .into_any(),
            ),
        }
    };
    view! {
        <div class="ct of pc-main" on:click=move |ev| if on_empty(&ev) && !form.open.get_untracked() { picked.set(None) }>
            <section class="list-pane ct-list">
                <div class="ct-head">
                    <h1 class="t-title">{tr("tool-papers")}</h1>
                    {move || can_add().then(|| view! {
                        <Button label=tr("ct-add") disabled=offline on_click=add />
                    })}
                    {more}
                </div>
                // With the form open, it says so itself.
                {move || (!form.open.get()).then(offline_note)}
                <Show when=move || !blocked()>{views}</Show>
                {list}
            </section>
            {pane}
            {sheets()}
        </div>
    }
    .into_any()
}

fn book_me(lang: Lang) -> String {
    match lang {
        Lang::Ar => "عبد الله عطية",
        _ => "Abdallah Attia",
    }
    .into()
}

/// The papers Figma draws, on Tue 8 Dec 2026.
fn sample(lang: Lang) -> Book {
    let n = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let me = book_me(lang);
    let director = || n("The director", "Le directeur", "المدير");
    let paper = |id: &str, title: String, day: &str, to: String, status: Status| Paper {
        id: id.into(),
        title,
        day: day.into(),
        recipient: Some(to),
        status: Some(status),
        by: Some(me.clone()),
        title_name: Some("President".into()),
        title_builtin: Some("president".into()),
        scans: vec![sample_page("one")],
        ..Paper::default()
    };
    let kept = |id: &str, title: String, day: &str| Paper {
        id: id.into(),
        title,
        day: day.into(),
        by: Some(n("Lina Saadi", "Lina Saadi", "لينا سعدي")),
        title_name: Some("Secretary".into()),
        title_builtin: Some("secretary".into()),
        scans: vec![sample_page("one")],
        ..Paper::default()
    };
    let guests = Paper {
        scans: ["one", "two"].map(sample_page).to_vec(),
        updates: vec![Step {
            by: Some(me.clone()),
            on: "2026-12-07".into(),
            at: "10:20".into(),
            body: Some(n(
                "Handed in at the security office, stamped copy scanned.",
                "Déposé au bureau de la sécurité, copie tamponnée scannée.",
                "سُلّمت في مكتب الأمن، ومُسحت النسخة المختومة.",
            )),
            ..Step::default()
        }],
        ..paper(
            "guests",
            n(
                "Let 3 guests from Brandt into IGEE, Tue 15 Dec",
                "Faire entrer 3 invités de Brandt à l’IGEE, mar. 15 déc.",
                "دخول 3 ضيوف من Brandt إلى IGEE، الثلاثاء 15 ديسمبر",
            ),
            "2026-12-07",
            n(
                "The head of security",
                "Le chef de la sécurité",
                "مسؤول الأمن",
            ),
            Status::Waiting,
        )
    };
    Book {
        edit: true,
        limited: false,
        papers: vec![
            guests,
            paper(
                "room",
                n(
                    "Room A103 every Tuesday, 18:00 to 20:00",
                    "Salle A103 chaque mardi, de 18:00 à 20:00",
                    "القاعة A103 كل ثلاثاء، من 18:00 إلى 20:00",
                ),
                "2026-11-30",
                n(
                    "The director of studies",
                    "Le directeur des études",
                    "مدير الدراسات",
                ),
                Status::Accepted,
            ),
            paper(
                "amphi",
                n(
                    "Amphitheatre B for Hack It 2027, Sat 23 Jan",
                    "Amphithéâtre B pour Hack It 2027, sam. 23 janv.",
                    "المدرج B لـ Hack It 2027، السبت 23 جانفي",
                ),
                "2026-11-25",
                director(),
                Status::Waiting,
            ),
            paper(
                "lab",
                n(
                    "Late access to the lab during exams",
                    "Accès tardif au labo pendant les examens",
                    "الدخول المتأخر إلى المخبر أثناء الامتحانات",
                ),
                "2026-11-15",
                n(
                    "The head of the electronics department",
                    "Le chef du département d’électronique",
                    "رئيس قسم الإلكترونيك",
                ),
                Status::Refused,
            ),
            paper(
                "hall",
                n(
                    "Hall for the open day, Sat 12 Dec",
                    "Hall pour les portes ouvertes, sam. 12 déc.",
                    "البهو ليوم الأبواب المفتوحة، السبت 12 ديسمبر",
                ),
                "2026-11-10",
                director(),
                Status::Accepted,
            ),
            kept(
                "material",
                n(
                    "Material we asked for, start of the year",
                    "Matériel demandé, début d’année",
                    "العتاد الذي طلبناه، بداية السنة",
                ),
                "2026-10-04",
            ),
            kept(
                "founding",
                n(
                    "The club’s founding papers, 2014",
                    "Les statuts du club, 2014",
                    "وثائق تأسيس النادي، 2014",
                ),
                "2026-10-01",
            ),
            kept(
                "insurance",
                n(
                    "Insurance for the Roboko trip",
                    "Assurance pour le voyage Roboko",
                    "تأمين رحلة Roboko",
                ),
                "2026-09-26",
            ),
        ],
    }
}

fn sample_page(id: &str) -> Scan {
    Scan {
        id: id.into(),
        name: format!("{id}.jpg"),
        mime: "image/jpeg".into(),
    }
}

/// The blank page Figma draws for a scan.
fn sample_scan(rtl: bool) -> String {
    let lines = [
        (23, 160),
        (36, 75),
        (75, 160),
        (87, 160),
        (98, 142),
        (110, 160),
        (121, 125),
        (145, 160),
        (156, 150),
        (168, 117),
        (208, 80),
    ];
    let lines: String = lines
        .into_iter()
        .map(|(y, w)| {
            let x = if (y == 208) != rtl { 180 - w } else { 20 };
            format!(
                "%3Crect x='{x}' y='{y}' width='{w}' height='3.5' rx='1.5' fill='%238c8f99'/%3E"
            )
        })
        .collect();
    format!(
        "data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 200 266'%3E%3Crect width='200' height='266' fill='%23f5f2eb'/%3E{lines}%3C/svg%3E"
    )
}

/// What the guests' paper got: the words in the update, and in the sheet before it.
fn sample_answer(lang: Lang, status: Status) -> String {
    match (lang, status) {
        (Lang::En, Status::Refused) => {
            "Refused: guests only on weekdays before 17:00. We’ll ask again for Mon 14 Dec."
        }
        (Lang::Fr, Status::Refused) => {
            "Refusé : invités seulement en semaine avant 17:00. Nous redemanderons pour le lun. 14 déc."
        }
        (Lang::Ar, Status::Refused) => {
            "مرفوضة: الضيوف أيام الأسبوع فقط قبل 17:00. سنطلب من جديد ليوم الإثنين 14 ديسمبر."
        }
        (Lang::En, _) => "Accepted. The guests give their ID cards at the gate.",
        (Lang::Fr, _) => "Accepté. Les invités laissent leur carte d’identité à l’entrée.",
        (Lang::Ar, _) => "مقبولة. يسلّم الضيوف بطاقات هويتهم عند البوابة.",
    }
    .into()
}

/// The states of P7.08, over the guests' paper or the form.
fn show_doing(lang: Lang, doing: Doing, book: &mut Book, state: &str, this_year: i32) {
    let Some(guests) = book.papers.iter_mut().find(|p| p.id == "guests") else {
        return;
    };
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let form = doing.form;
    match state {
        "accepted" | "refused" => {
            let status = match state {
                "accepted" => Status::Accepted,
                _ => Status::Refused,
            };
            guests.status = Some(status);
            guests.updates.push(Step {
                by: Some(say("Lina Saadi", "Lina Saadi", "لينا سعدي")),
                on: "2026-12-09".into(),
                at: "14:05".into(),
                status: Some(status),
                body: Some(sample_answer(lang, status)),
                scans: Vec::new(),
            });
        }
        "update" | "answerscan" | "notupdated" => {
            doing.update(guests);
            doing.status.set(Status::Accepted);
            doing.said.set(sample_answer(lang, Status::Accepted));
            if state == "answerscan" {
                doing.pages.fill(&[sample_page("one")]);
            }
            if state == "notupdated" {
                doing.update_failed.set(Some("D-503".into()));
            }
        }
        "remind" => doing.remind(lang, guests, guests.by.as_deref(), this_year),
        "delete" | "notdeleted" => {
            doing.delete(guests);
            if state == "notdeleted" {
                doing.delete_failed.set(Some("F-502".into()));
            }
        }
        "scan" => doing.viewer.show(guests.scans.clone(), 0),
        "pdf" => doing.pdf_going.set(Some(guests.id.clone())),
        "nopdf" => doing
            .pdf_failed
            .set(Some((guests.id.clone(), "D-503".into()))),
        "edit" => {
            guests.parts = vec![Part {
                kind: PartKind::Date,
                label: say("Guests come", "Arrivée des invités", "قدوم الضيوف"),
                value: "2026-12-15".into(),
                ..Part::default()
            }];
            form.edit(guests);
        }
        "add" | "uploading" | "stopped" | "toobig" | "notitle" | "notsaved" | "formoffline"
        | "camera" | "nocamera" | "missingcamera" | "parts" => {
            let mut new = Paper {
                id: String::new(),
                scans: Vec::new(),
                ..guests.clone()
            };
            if state == "notitle" {
                new.title.clear();
            }
            form.show(&new);
            form.pages.show_state(state);
            match state {
                "notitle" => form.show_tried(),
                "notsaved" => form.failed.set(Some("D-500".into())),
                "uploading" => form.pages.waits.set(true),
                "parts" => form.show_kinds(lang),
                _ => {}
            }
        }
        _ => {}
    }
}

/// `#papers-<state>`: Figma's official papers.
#[component]
pub fn PapersPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let today = Day {
        year: 2026,
        month: 12,
        day: 8,
    };
    let mut book = sample(lang);
    let look = Look::new(today);
    let is = |s: &str| state == s;
    let kept_one = matches!(state.as_str(), "kept" | "keptpaper");
    look.kept.set(kept_one || is("nothingkept"));
    let doing = Doing::new();
    show_doing(lang, doing, &mut book, &state, today.year);
    match state.as_str() {
        "empty" | "nothingkept" | "noneread" => book.papers.clear(),
        "limited" => {
            book.limited = true;
            book.papers
                .retain(|p| matches!(p.id.as_str(), "guests" | "lab"));
        }
        _ => {}
    }
    book.edit = !matches!(state.as_str(), "readonly" | "noneread");
    if pc {
        look.picked.set(match state.as_str() {
            "empty" | "nothingkept" | "noneread" | "loading" | "error" | "blocked" => None,
            "gone" => Some("gone".into()),
            "kept" | "keptpaper" => Some("material".into()),
            _ => Some("guests".into()),
        });
    } else if !matches!(
        state.as_str(),
        "full"
            | "kept"
            | "options"
            | "readonly"
            | "limited"
            | "empty"
            | "nothingkept"
            | "noneread"
            | "loading"
            | "error"
            | "offline"
            | "blocked"
    ) {
        look.picked.set(Some(
            match state.as_str() {
                "gone" => "gone",
                "keptpaper" => "material",
                _ => "guests",
            }
            .to_string(),
        ));
    }
    let offline = is("offline") || is("formoffline");
    let options_open = is("options");
    let shown = match state.as_str() {
        "loading" => PapersState::Loading,
        "error" => PapersState::Error("D-503".into()),
        "blocked" => PapersState::Error("A-403".into()),
        _ => PapersState::Ready(book),
    };
    let nothing = Callback::new(|_: ()| ());
    let page = Some(sample_scan(lang == Lang::Ar));
    let urls = ["one", "two", "large one", "large two"]
        .map(|k| (k.to_string(), page.clone()))
        .into();
    let shots = Shots {
        urls: RwSignal::new(urls),
        want: Callback::new(|_| ()),
    };
    let me = book_me(lang);
    let acts = Acts {
        on_save: nothing,
        on_send: Callback::new(|_| ()),
        on_update: nothing,
        on_delete: nothing,
        on_download: Callback::new(|_| ()),
        on_pdf: Callback::new(|_| ()),
        me: Signal::stored(Some(me)),
    };
    let camera = match state.as_str() {
        "camera" => Some(Camera::On),
        "nocamera" => Some(Camera::Blocked),
        "missingcamera" => Some(Camera::Missing),
        _ => None,
    };
    let paper_options_open = is("more");
    let screen = view! {
        <OfficialPapers state=Signal::stored(shown) look=look today=today phone=!pc offline=offline
            loaded_at=Signal::stored(offline.then(|| "09:40".to_string()))
            on_retry=nothing on_back=nothing doing=doing acts=acts shots=shots
            options_open=options_open paper_options_open=paper_options_open camera_start=camera />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics, Tool::OfficialPapers])
            selected=RwSignal::new("papers")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shared::export::unmarked;

    fn d(s: &str) -> Day {
        Day::parse(s).unwrap()
    }

    #[test]
    fn a_year_starts_in_september() {
        assert_eq!(year_of(d("2026-09-01")), 2026);
        assert_eq!(year_of(d("2027-08-31")), 2026);
        let book = sample(Lang::En);
        assert_eq!(years(&book, d("2027-10-01")), [2027, 2026]);
        assert_eq!(shown(&book, true, "2026").len(), 3);
        assert_eq!(shown(&book, false, "2025").len(), 0);
    }

    #[test]
    fn who_it_went_to_joins_the_sentence() {
        let to = |lang, who| unmarked(&to_whom(lang, who));
        assert_eq!(
            to(Lang::En, "The head of security"),
            "To the head of security"
        );
        assert_eq!(to(Lang::En, "Theodore"), "To Theodore");
        assert_eq!(to(Lang::Fr, "Le directeur"), "Au directeur");
        assert_eq!(to(Lang::Fr, "L’administration"), "À l’administration");
        assert_eq!(to(Lang::Fr, "Léa Benali"), "À Léa Benali");
        assert_eq!(to(Lang::Ar, "مدير الدراسات"), "إلى مدير الدراسات");
    }

    #[test]
    fn it_waits_from_the_day_it_was_handed_in() {
        let book = sample(Lang::En);
        let says = |i: usize, today: &str| {
            status_line(Lang::En, &book.papers[i], d(today)).map(|s| unmarked(&s))
        };
        assert_eq!(says(0, "2026-12-08").as_deref(), Some("Waiting 1 day"));
        assert_eq!(says(0, "2026-12-07").as_deref(), Some("Waiting"));
        assert_eq!(says(2, "2026-12-08").as_deref(), Some("Waiting 13 days"));
        assert_eq!(says(1, "2027-12-08").as_deref(), Some("Accepted"));
        assert_eq!(says(5, "2026-12-08"), None);
    }
}
