//! Calling a meeting (P7.14: 407:50306, its people 407:50396, not sent 408:84947, a place
//! missing 408:84989), and changing one. Half written, it stays until it is sent.

use std::collections::BTreeSet;

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::meetings::{Draft, For, Page, Title};
use wameedh_supa::text::Block;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichText, RowEnd, SearchField, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::comma;
use crate::screens::no_posts::Finder;
use crate::screens::search::plain;
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::ticket::failure;
use crate::screens::ticket_words::{args, day_said, target_name};

#[derive(Clone, Copy)]
pub struct MeetingForm {
    pub open: RwSignal<bool>,
    /// The one being changed; empty for a new one.
    pub id: RwSignal<String>,
    pub title: RwSignal<String>,
    pub day: RwSignal<String>,
    pub time: RwSignal<String>,
    pub place: RwSignal<String>,
    pub to: RwSignal<Vec<For>>,
    pub programme: RwSignal<Vec<Block>>,
    /// The titles there are to invite.
    pub titles: RwSignal<Vec<Title>>,
    pub finder: Finder,
    pub choosing: RwSignal<bool>,
    pub tried: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl MeetingForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            id: RwSignal::new(String::new()),
            title: RwSignal::new(String::new()),
            day: RwSignal::new(String::new()),
            time: RwSignal::new(String::new()),
            place: RwSignal::new(String::new()),
            to: RwSignal::new(Vec::new()),
            programme: RwSignal::new(Vec::new()),
            titles: RwSignal::new(Vec::new()),
            finder: Finder::new(),
            choosing: RwSignal::new(false),
            tried: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    /// Nothing written stays.
    pub fn end(&self) {
        for s in [self.id, self.title, self.day, self.time, self.place] {
            s.set(String::new());
        }
        self.to.set(Vec::new());
        self.programme.set(Vec::new());
        self.finder.words.set(String::new());
        for s in [self.open, self.choosing, self.tried, self.saving] {
            s.set(false);
        }
        self.failed.set(None);
    }

    /// A new one: what was half written comes back.
    pub fn add(&self) {
        if !self.id.with_untracked(String::is_empty) {
            self.end();
        }
        self.open.set(true);
    }

    pub fn edit(&self, p: &Page) {
        self.end();
        self.id.set(p.row.id.clone());
        self.title.set(p.row.title.clone());
        self.day.set(p.row.day.clone());
        self.time.set(p.row.time.clone());
        self.place.set(p.row.place.clone());
        self.to.set(p.to.clone());
        self.programme.set(p.programme.clone());
        self.open.set(true);
    }

    pub fn written(&self) -> Draft {
        Draft {
            id: self.id.get_untracked(),
            title: self.title.get_untracked().trim().into(),
            day: self.day.get_untracked(),
            time: self.time.get_untracked(),
            place: self.place.get_untracked().trim().into(),
            to: self.to.get_untracked(),
            programme: self.programme.get_untracked(),
        }
    }

    /// How many people that makes, each once.
    pub fn people(&self) -> usize {
        let titles = self.titles.get();
        self.to.with(|to| count(to, &titles))
    }
}

impl Default for MeetingForm {
    fn default() -> Self {
        Self::new()
    }
}

fn count(to: &[For], titles: &[Title]) -> usize {
    let mut all = BTreeSet::new();
    // A title that isn't read yet counts for what it brought.
    let mut unread = 0;
    for x in to {
        match (&x.title, &x.id) {
            (Some(id), _) => match titles.iter().find(|t| t.id == *id) {
                Some(t) => all.extend(t.people.iter().cloned()),
                None => unread += x.people as usize,
            },
            (None, Some(id)) => {
                all.insert(id.clone());
            }
            _ => {}
        }
    }
    all.len() + unread
}

/// "The board (9), Dr. Karim Benali".
pub fn invited_line(lang: Lang, to: &[For]) -> String {
    let one = |x: &For| match &x.title {
        Some(_) => format!(
            "{} ({})",
            target_name(lang, x.builtin.as_deref(), &x.name),
            x.people
        ),
        None => x.name.clone(),
    };
    to.iter().map(one).collect::<Vec<_>>().join(comma(lang))
}

pub fn people_n(lang: Lang, n: usize) -> String {
    t(
        lang,
        "tkt-people-n",
        Some(&args([("n", (n as u32).into())])),
    )
}

#[component]
pub fn MeetingFormPage(
    form: MeetingForm,
    phone: bool,
    today: Day,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let new = move || form.id.with(String::is_empty);
    let missing = move |value: RwSignal<String>, key: &'static str| {
        Signal::derive(move || {
            (form.tried.get() && value.with(|v| v.trim().is_empty()))
                .then(|| t(ui.lang.get(), key, None))
        })
    };
    let root = NodeRef::<leptos::html::Div>::new();
    let send = Callback::new(move |()| {
        form.tried.set(true);
        let empty = [form.title, form.day, form.time, form.place]
            .iter()
            .any(|s| s.with_untracked(|v| v.trim().is_empty()));
        if empty || form.to.with_untracked(Vec::is_empty) {
            // To the first one that is missing.
            request_animation_frame(move || {
                use wasm_bindgen::JsCast;
                let at = "[aria-invalid=\"true\"], .mee-missing button";
                if let Some(el) = root
                    .try_get_untracked()
                    .flatten()
                    .and_then(|r| r.query_selector(at).ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                {
                    let _ = el.focus();
                }
            });
            return;
        }
        on_save.run(());
    });
    let day_open = RwSignal::new(false);
    let time_open = RwSignal::new(false);
    let focus_day = RwSignal::new("date");
    let focus_time = RwSignal::new("start");
    let ends = RwSignal::new(String::new());
    let day_shown = Signal::derive(move || day_said(ui.lang.get(), &form.day.get(), today));
    let time_shown = Signal::derive(move || form.time.get());
    let whom = Signal::derive(move || {
        let lang = ui.lang.get();
        form.to.with(|to| {
            if to.is_empty() {
                t(lang, "mee-people-none", None)
            } else {
                invited_line(lang, to)
            }
        })
    });
    let caption = move |bad: Signal<Option<String>>| {
        move || {
            bad.get()
                .map(|s| view! { <p class="t-caption mee-wrong">{s}</p> })
        }
    };
    let (no_day, no_time) = (
        missing(form.day, "mee-no-day"),
        missing(form.time, "mee-no-time"),
    );
    let no_people = Signal::derive(move || {
        (form.tried.get() && form.to.with(Vec::is_empty))
            .then(|| t(ui.lang.get(), "mee-no-people", None))
    });
    let label = Signal::derive(move || {
        let lang = ui.lang.get();
        if !new() {
            return t(lang, "mee-save", None);
        }
        if form.failed.with(Option::is_some) {
            return t(lang, "mee-again", None);
        }
        match form.people() {
            0 => t(lang, "mee-invite-none", None),
            n => t(lang, "mee-invite", Some(&args([("n", (n as u32).into())]))),
        }
    });
    let title = Signal::derive(move || {
        let key = if new() { "mee-new" } else { "mee-edit" };
        t(ui.lang.get(), key, None)
    });
    let back = Callback::new(move |()| {
        if new() {
            form.open.set(false)
        } else {
            form.end()
        }
    });
    let wrong = move || {
        let key = if new() {
            "mee-not-sent"
        } else {
            "mee-not-saved"
        };
        failure(ui.lang.get(), key, form.failed.get())
    };
    let waits = move || {
        offline.get().then(|| {
            view! {
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{tr("mee-offline-form")}</span>
                </p>
            }
        })
    };
    let fields = move || {
        view! {
            {wrong}
            {waits}
            <TextField label=tr("mee-title") value=form.title error=missing(form.title, "mee-no-title") />
            <div class="mee-when">
                <div class:mee-missing=move || no_day.with(Option::is_some)>
                    <PickBox label=tr("mee-day") shown=day_shown on_click=Callback::new(move |_| day_open.set(true)) />
                    {caption(no_day)}
                </div>
                <div class:mee-missing=move || no_time.with(Option::is_some)>
                    <PickBox label=tr("mee-time") shown=time_shown on_click=Callback::new(move |_| time_open.set(true)) />
                    {caption(no_time)}
                </div>
            </div>
            <TextField label=tr("mee-place") value=form.place error=missing(form.place, "mee-no-place") />
            <div class:mee-missing=move || no_people.with(Option::is_some)>
                <ListCard>
                    <ListRow title=tr("mee-people") caption=whom end=RowEnd::Chevron
                        on_click=Callback::new(move |_| form.choosing.set(true)) />
                </ListCard>
                {caption(no_people)}
            </div>
            <RichText label=tr("mee-programme") value=form.programme disabled=form.saving files=None />
            <DateTimeSheet open=day_open day=form.day starts=RwSignal::new(String::new()) ends=ends
                marked=Signal::stored(Vec::new()) focus=focus_day day_only=true />
            <DateTimeSheet open=time_open day=form.day starts=form.time ends=ends
                marked=Signal::stored(Vec::new()) focus=focus_time single=true />
        }
    };
    let choosing = move || form.choosing.get();
    let nav = move || {
        let go = Callback::new(move |()| {
            if form.choosing.get_untracked() {
                form.choosing.set(false)
            } else {
                back.run(())
            }
        });
        view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=go /> }
    };
    let head = move || {
        if choosing() {
            t(ui.lang.get(), "mee-people", None)
        } else {
            title.get()
        }
    };
    let button = move || {
        if choosing() {
            view! { <Button label=tr("mee-done") on_click=Callback::new(move |()| form.choosing.set(false)) /> }.into_any()
        } else {
            view! { <Button label=label busy=form.saving disabled=offline on_click=send /> }
                .into_any()
        }
    };
    let body = view! {
        <div class="mee-fields" node_ref=root>
            <Show when=choosing fallback=fields><ChoosePeople form=form /></Show>
        </div>
    };
    if phone {
        return view! {
            <div class="auth-nav give-nav ct-nav">{nav()}</div>
            <div class="ct-page mee-page">
                <h1 class="t-large-title">{head}</h1>
                {body}
            </div>
            <div class="ct-form-bar">{button}</div>
        }
        .into_any();
    }
    view! {
        <div class="mee-pane mee-form">
            // Its people are a step of it, with a way back; the form itself closes with Cancel.
            <div class="mee-top"><Show when=choosing>{nav()}</Show><h2 class="t-title">{head}</h2></div>
            {body}
            <div class="ct-form-end">
                <Show when=move || !choosing()>
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet disabled=form.saving on_click=back />
                </Show>
                {button}
            </div>
        </div>
    }
    .into_any()
}

/// Its people (407:50396): by name, by title or by team.
#[component]
fn ChoosePeople(form: MeetingForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let is = |a: &For, b: &For| a.title == b.title && (a.title.is_some() || a.id == b.id);
    let has = move |x: &For| form.to.with(|l| l.iter().any(|y| is(x, y)));
    let add = move |x: For| {
        if !untrack(|| has(&x)) {
            form.to.update(|l| l.push(x));
        }
        form.finder.words.set(String::new());
    };
    let chosen = move || {
        let lang = ui.lang.get();
        let titles = form.titles.get();
        let all = form.to.get();
        if all.is_empty() {
            return None;
        }
        let head = t(
            lang,
            "mee-chosen",
            Some(&args([("n", (count(&all, &titles) as u32).into())])),
        );
        let rows = all
            .into_iter()
            .map(|x| {
                let (name, caption) = match &x.title {
                    Some(id) => {
                        let n = titles
                            .iter()
                            .find(|t| t.id == *id)
                            .map_or(x.people as usize, |t| t.people.len());
                        let n = args([("n", (n as u32).into())]);
                        (
                            target_name(lang, x.builtin.as_deref(), &x.name),
                            Some(t(lang, "mee-by-title", Some(&n))),
                        )
                    }
                    None => (x.name.clone(), None),
                };
                let off = t(
                    lang,
                    "mee-remove",
                    Some(&args([("name", name.clone().into())])),
                );
                view! {
                    <div class="row mee-chosen">
                        <span class="row-text">
                            <span class="row-title t-body" dir="auto">{name}</span>
                            {caption.map(|c| view! { <span class="row-caption t-caption">{c}</span> })}
                        </span>
                        <IconButton icon=Icon::Close label=off
                            on_click=Callback::new(move |_| form.to.update(|l| l.retain(|y| !is(&x, y)))) />
                    </div>
                }
            })
            .collect_view();
        Some(view! {
            <h3 class="t-headline mee-head">{head}</h3>
            <ListCard>{rows}</ListCard>
        })
    };
    let titles = move || {
        let lang = ui.lang.get();
        let typed = form.finder.words.with(|w| plain(w));
        let rows: Vec<_> = form
            .titles
            .get()
            .into_iter()
            .filter_map(|x| {
                let said = target_name(lang, x.builtin.as_deref(), &x.name);
                let found = plain(&format!("{said} {}", x.name));
                let one = For {
                    title: Some(x.id),
                    name: x.name,
                    builtin: x.builtin,
                    people: x.people.len() as u32,
                    ..For::default()
                };
                (typed.split_whitespace().all(|w| found.contains(w)) && !has(&one))
                    .then_some((said, one))
            })
            .map(|(said, one)| {
                let n = one.people as usize;
                let pick = Callback::new(move |_| add(one.clone()));
                // A title held by one says enough.
                if n == 1 {
                    return view! { <ListRow title=said end=RowEnd::Chevron on_click=pick /> }
                        .into_any();
                }
                let n = people_n(lang, n);
                view! { <ListRow title=said caption=n end=RowEnd::Chevron on_click=pick /> }
                    .into_any()
            })
            .collect();
        (!rows.is_empty()).then(|| {
            view! {
                <h3 class="t-headline mee-head">{tr("mee-titles")}</h3>
                <ListCard>{rows}</ListCard>
            }
        })
    };
    let found = move || {
        let all = form.finder.found.get();
        if all.is_empty() {
            return form.finder.none.get().then(|| {
                view! { <p class="t-body mee-none" role="status">{tr("tg-none")}</p> }.into_any()
            });
        }
        let rows = all
            .into_iter()
            .map(|p| {
                let user = p
                    .username
                    .map(|u| format!("\u{2066}@{u}\u{2069}"))
                    .unwrap_or_default();
                let one = For {
                    id: Some(p.id),
                    name: p.name.clone(),
                    ..For::default()
                };
                view! {
                    <ListRow title=p.name caption=user end=RowEnd::Chevron
                        on_click=Callback::new(move |_| add(one.clone())) />
                }
            })
            .collect_view();
        Some(
            view! {
                <h3 class="t-headline mee-head">{tr("tkt-form-people")}</h3>
                <ListCard>{rows}</ListCard>
            }
            .into_any(),
        )
    };
    view! {
        <SearchField hint=tr("mee-search-people") value=form.finder.words clear_label=tr("search-clear") />
        {found}
        {chosen}
        {titles}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn title(id: &str, people: &[&str]) -> Title {
        Title {
            id: id.into(),
            people: people.iter().map(|p| p.to_string()).collect(),
            ..Title::default()
        }
    }

    #[test]
    fn each_person_counts_once() {
        let titles = [title("board", &["a", "b"]), title("media", &["b", "c"])];
        let by = |t: &str| For {
            title: Some(t.into()),
            people: 2,
            ..For::default()
        };
        let one = |p: &str| For {
            id: Some(p.into()),
            ..For::default()
        };
        assert_eq!(
            count(&[by("board"), by("media"), one("a"), one("z")], &titles),
            4
        );
        assert_eq!(
            count(&[by("board"), one("z")], &[]),
            3,
            "before they are read"
        );
    }

    #[test]
    fn who_was_invited() {
        let to = [
            For {
                title: Some("t".into()),
                name: "Roboko".into(),
                people: 9,
                ..For::default()
            },
            For {
                name: "Karim".into(),
                ..For::default()
            },
        ];
        assert_eq!(invited_line(Lang::En, &to), "Roboko (9), Karim");
    }
}
