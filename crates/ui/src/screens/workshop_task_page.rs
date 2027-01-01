//! P3.02 A task and handing it in (94:2643): when it is due, what it asks, its files, then
//! "Your work": what was added, a note, and Hand in, which asks once because it can't be
//! undone (R147).

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::{State, TaskPage, Work};
use wameedh_supa::session_content::Attached;
use wameedh_supa::text::is_safe_link;

use crate::app::Ui;
use crate::controls::rich_dom::link_for;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, SkeletonCard, TextArea,
    TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::not_loaded;
use crate::screens::learning::{Page, failed_note, offline_note, skeleton};
use crate::screens::session_files::{ContentForm, Going, link_name};
use crate::screens::task_words::{done, due, handed, say, sentences, team_name};
use crate::screens::workshop_task_files::{FileRows, Opens, Words, name_of};
use crate::shared::load::Load;

/// What is put together before it is handed in.
#[derive(Clone, Copy)]
pub struct WorkForm {
    /// The files and links; its text isn't used.
    pub files: ContentForm,
    pub note: RwSignal<String>,
    pub handing: RwSignal<bool>,
    /// "Hand in now?" is open.
    pub asking: RwSignal<bool>,
    pub adding: RwSignal<bool>,
    pub linking: RwSignal<bool>,
    link: RwSignal<String>,
    pub link_wrong: RwSignal<bool>,
    /// What didn't go, over the files: handing in, a file that stopped, a change.
    pub failed: RwSignal<Option<String>>,
}

impl WorkForm {
    pub fn new() -> Self {
        Self {
            files: ContentForm::new(),
            note: RwSignal::new(String::new()),
            handing: RwSignal::new(false),
            asking: RwSignal::new(false),
            adding: RwSignal::new(false),
            linking: RwSignal::new(false),
            link: RwSignal::new(String::new()),
            link_wrong: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    /// Another task's: nothing of the last one stays.
    pub fn clear(&self) {
        self.files.fill(None, None);
        self.note.set(String::new());
        self.handing.set(false);
        self.asking.set(false);
        self.adding.set(false);
        self.linking.set(false);
        self.failed.set(None);
    }

    /// A drawn state, on the debug pages.
    #[cfg(debug_assertions)]
    pub fn typed_link(&self, typed: &str, wrong: bool) {
        self.link.set(typed.into());
        self.linking.set(true);
        let me = *self;
        set_timeout(
            move || me.link_wrong.set(wrong),
            std::time::Duration::from_millis(50),
        );
    }

    fn is_empty(&self) -> bool {
        self.files
            .files
            .with(|f| f.iter().all(|r| r.going != Going::There))
            && self.note.with(|n| n.trim().is_empty())
    }
}

impl Default for WorkForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct WorkActs {
    /// Sends one: the row it has in the form, and the file.
    pub attach: Callback<(u32, web_sys::File)>,
    pub link: Callback<Attached>,
    /// Takes off the one of this row.
    pub remove: Callback<u32>,
    pub hand_in: Callback<()>,
}

/// "3.2 of 8 MB".
fn so_far(lang: Lang, size: u64, percent: u8) -> String {
    let mb = |n: f64| {
        let s = format!("{n:.1}");
        let s = s.strip_suffix(".0").unwrap_or(&s).to_string();
        if lang == Lang::Fr {
            s.replace('.', ",")
        } else {
            s
        }
    };
    let all = size as f64;
    // A small one says how far in KB.
    let (unit, key) = if all < 1_000_000.0 {
        (1_000.0, "ls-so-far-kb")
    } else {
        (1_000_000.0, "ls-so-far")
    };
    say(
        lang,
        key,
        [
            ("at", mb(all * f64::from(percent) / 100.0 / unit)),
            ("size", mb(all / unit)),
        ],
    )
}

/// "tmp102-reading.mp4 stopped uploading. Check your connection and try again. Error F-500".
pub fn stopped(lang: Lang, name: &str, code: &str) -> String {
    say(
        lang,
        "ls-stopped",
        [("name", name.to_string()), ("code", code.to_string())],
    )
}

/// "recording.mp4 is over 100 MB. Share a Drive link instead. Error F-413".
pub fn over(lang: Lang, name: &str, limit: u64) -> String {
    say(
        lang,
        "ls-too-big",
        [
            ("name", name.to_string()),
            ("limit", (limit / 1_000_000).to_string()),
        ],
    )
}

#[component]
pub fn TaskView(
    #[prop(into)] state: Signal<Load<TaskPage>>,
    form: WorkForm,
    acts: WorkActs,
    on_open: Opens,
    on_back: Callback<()>,
    on_retry: Callback<()>,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
    /// At the end of the phone's bar.
    #[prop(optional, into)]
    end: Option<ViewFn>,
    /// After it, for who checks a project's task (P6.19).
    #[prop(optional)]
    checked: Option<Callback<TaskPage, Option<AnyView>>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // A project's: its mentor opens a hand-in again, not an organiser.
    let project =
        Signal::derive(move || state.with(|s| matches!(s, Load::Ready(p) if p.project.is_some())));
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            Load::Loading => view! { <SkeletonCard />{skeleton(3)} }.into_any(),
            Load::Error(code) => not_loaded(lang, "ls-task-error", code, on_retry),
            Load::Ready(p) => {
                let whose = match (&p.line.team, p.session_n) {
                    _ if p.project.is_some() => {
                        Some(super::project_space::who_of(lang, &p.line)).filter(|w| !w.is_empty())
                    }
                    (Some(m), _) => Some(team_name(lang, m)),
                    (None, Some(n)) => Some(say(lang, "ls-session-n", [("n", n.to_string())])),
                    _ => None,
                };
                let head = sentences(whose.into_iter().chain([due(lang, &p.line)]));
                let may = p.may;
                let mine = !p.runs || p.project.is_some() && may;
                let checked = checked.and_then(|c| c.run(p.clone()));
                view! {
                    <p class="t-label ls-line">{head}</p>
                    {move || (offline.get() && may).then(|| offline_note(t(ui.lang.get(), "ls-task-offline", None)))}
                    <h1 class="t-large-title" dir="auto">{p.line.title.clone()}</h1>
                    <Words blocks=p.body.clone() files=None />
                    {(!p.files.is_empty()).then(|| view! {
                        <section class="ls-files">
                            <h2 class="t-label">{t(lang, "ls-task-files", None)}</h2>
                            <FileRows files=p.files.clone() on_open=on_open />
                        </section>
                    })}
                    {(mine && (p.project.is_none() || p.line.mine)).then(|| view! {
                        <WorkBox page=p form=form acts=acts on_open=on_open offline=offline phone=phone />
                    })}
                    {checked}
                }
                .into_any()
            }
        }
    };
    view! {
        <Page phone=phone on_back=on_back end=end.map(|e| e.run())>{body}</Page>
        <WorkSheets form=form acts=acts project=project phone=phone />
    }
}

/// Before it is handed in, what is added and the way to; after, what was handed in.
#[component]
fn WorkBox(
    page: TaskPage,
    form: WorkForm,
    acts: WorkActs,
    on_open: Opens,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let l = &page.line;
    let title = if l.for_team {
        "ls-team-work"
    } else {
        "ls-your-work"
    };
    let stands = match l.state {
        State::Done if page.project.is_some() => Some(t(lang, "psp-validated", None)),
        State::Done => Some(t(lang, "ls-done", None)),
        State::Handed => Some(handed(lang, l.at.as_deref(), l.late)),
        State::Closed => Some(t(lang, "ls-not-handed", None)),
        State::Reopened => Some(t(lang, "ls-reopened", None)),
        _ => None,
    };
    // Opened again: what the mentor said of it, over the work.
    let word = page
        .work
        .clone()
        .filter(|_| page.may && page.project.is_some())
        .and_then(|w| Some((w.done_by, w.comment?)))
        .map(|(by, said)| comment_of(by, said));
    let rest = if page.may {
        let once = match (l.for_team, l.state) {
            (_, State::Overdue) => "ls-once-late",
            (true, _) => "ls-once-team",
            _ => "ls-once",
        };
        view! { <Putting form=form acts=acts once=once offline=offline phone=phone /> }.into_any()
    } else {
        view! { <HandedIn work=page.work.clone().unwrap_or_default() for_team=l.for_team done=l.state == State::Done on_open=on_open /> }
            .into_any()
    };
    view! {
        <section class="ls-work">
            <div class="ls-work-head">
                <h2 class="t-headline">{tr(title)}</h2>
                {stands.map(|s| view! { <span class="t-label">{s}</span> })}
            </div>
            {word}
            {rest}
        </section>
    }
}

/// What was said of the work, under who said it.
fn comment_of(by: Option<String>, said: String) -> impl IntoView {
    view! {
        <div class="ls-comment">
            {by.map(|n| view! { <p class="t-label ls-line">{n}</p> })}
            <p class="t-body" dir="auto">{said}</p>
        </div>
    }
}

/// `done`: there is nothing left to hand in.
#[component]
pub fn HandedIn(work: Work, for_team: bool, done: bool, on_open: Opens) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let files = work
        .files
        .into_iter()
        .map(|f| {
            let name = name_of(&f);
            view! {
                <button type="button" class="ls-item ls-item-open" on:click=move |_| on_open.run(f.clone())>
                    <span class="t-body" dir="auto">{name}</span>
                </button>
            }
        })
        .collect_view();
    let by = work
        .by
        .filter(|_| for_team)
        .map(|n| say(lang, "ls-by", [("name", n)]));
    let comment = work.comment.map(|c| comment_of(work.done_by, c));
    view! {
        <div class="ls-items">{files}</div>
        {work.note.map(|n| view! { <p class="t-body ls-line ls-work-line" dir="auto">{n}</p> })}
        {by.map(|b| view! { <p class="t-body ls-line ls-work-line">{b}</p> })}
        {comment}
        {(!done).then(|| view! {
            <div class="ls-work-acts"><Button label=t(lang, "ls-hand-in", None) disabled=true /></div>
        })}
    }
}

#[component]
fn Putting(
    form: WorkForm,
    acts: WorkActs,
    once: &'static str,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let sending = move || {
        let lang = ui.lang.get();
        form.files
            .files
            .get()
            .into_iter()
            .filter_map(|r| match r.going {
                Going::Sending(n) => Some((r, n)),
                _ => None,
            })
            .map(|(r, n)| {
                let far = so_far(lang, r.of.size.unwrap_or_default(), n);
                let line = say(
                    lang,
                    "ls-uploading",
                    [("name", name_of(&r.of)), ("far", far)],
                );
                view! {
                    <p class="t-label-regular ls-going" role="status"><IconView icon=Icon::Alert size=18 /><span>{line}</span></p>
                }
            })
            .collect_view()
    };
    let items = move || {
        let lang = ui.lang.get();
        form.files
            .files
            .get()
            .into_iter()
            .filter(|r| r.going == Going::There)
            .map(|r| {
                let name = name_of(&r.of);
                let off = say(lang, "sf-take-off", [("name", name.clone())]);
                let key = r.key;
                view! {
                    <div class="ls-item">
                        <span class="t-body" dir="auto">{name}</span>
                        <IconButton icon=Icon::Close label=off disabled=Signal::derive(move || offline.get() || form.handing.get())
                            on_click=Callback::new(move |()| acts.remove.run(key)) />
                    </div>
                }
            })
            .collect_view()
    };
    let waits = Signal::derive(move || {
        offline.get() || form.is_empty() || form.files.is_sending() && !form.handing.get()
    });
    view! {
        {move || form.failed.get().map(failed_note)}
        {sending}
        <div class="ls-items">{items}</div>
        <div class="ls-work-acts">
            {move || form.files.failed.get().map(failed_note)}
            <div class="menu-anchor menu-anchor-wide">
                <Button label=tr("ls-add") kind=ButtonKind::Secondary disabled=Signal::derive(move || offline.get() || form.handing.get())
                    on_click=Callback::new(move |()| form.adding.set(true)) />
                {(!phone).then(|| view! { <AddMenu form=form acts=acts /> })}
            </div>
            <div class="hi-comment"><TextArea label=tr("ls-note") value=form.note disabled=form.handing /></div>
            <Button label=tr("ls-hand-in") disabled=waits busy=form.handing on_click=Callback::new(move |()| form.asking.set(true)) />
            <p class="t-caption">{tr(once)}</p>
        </div>
    }
}

/// The hidden boxes the device's own choosers open from.
#[derive(Clone, Copy)]
struct Choosers {
    camera: NodeRef<html::Input>,
    pictures: NodeRef<html::Input>,
    any: NodeRef<html::Input>,
}

#[component]
fn ChooserInputs(form: WorkForm, acts: WorkActs, of: Choosers) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let took = move |input: NodeRef<html::Input>| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let files: Vec<web_sys::File> = i
            .files()
            .map(|l| (0..l.length()).filter_map(|n| l.get(n)).collect())
            .unwrap_or_default();
        // The same file can be chosen again.
        i.set_value("");
        form.adding.set(false);
        form.failed.set(None);
        form.files.failed.set(None);
        for f in files {
            let (name, size, mime) = (f.name(), f.size() as u64, f.type_());
            if let Some(limit) = form.files.limits.get_untracked().of(&mime, false)
                && size > limit
            {
                let said = over(ui.lang.get_untracked(), &name, limit);
                form.files.failed.set(Some(said));
                continue;
            }
            let row = Attached {
                name: Some(name),
                size: Some(size),
                mime: Some(mime),
                ..Attached::default()
            };
            acts.attach.run((form.files.add(row, Going::Sending(0)), f));
        }
    };
    view! {
        <input type="file" hidden accept="image/*" capture="environment" node_ref=of.camera on:change=move |_| took(of.camera) />
        <input type="file" hidden multiple accept="image/*,video/*" node_ref=of.pictures on:change=move |_| took(of.pictures) />
        <input type="file" hidden multiple node_ref=of.any on:change=move |_| took(of.any) />
    }
}

fn choosers() -> Choosers {
    Choosers {
        camera: NodeRef::new(),
        pictures: NodeRef::new(),
        any: NodeRef::new(),
    }
}

fn press(input: NodeRef<html::Input>) -> Callback<()> {
    Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    })
}

/// PC: under its button, a file or a link.
#[component]
fn AddMenu(form: WorkForm, acts: WorkActs) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let of = choosers();
    let row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body" on:click=move |_| go.run(())>
                <span>{move || t(ui.lang.get(), key, None)}</span>
            </button>
        }
    };
    let link = Callback::new(move |()| {
        form.adding.set(false);
        form.link.set(String::new());
        form.linking.set(true);
    });
    view! {
        <ChooserInputs form=form acts=acts of=of />
        <Show when=move || form.adding.get()>
            <div class="menu-away" on:click=move |_| form.adding.set(false)></div>
            <div class="menu" role="menu" aria-label=move || t(ui.lang.get(), "ls-add", None)
                on:keydown=move |ev| if ev.key() == "Escape" { ev.stop_propagation(); form.adding.set(false) }>
                {row("ls-choose-file", press(of.any))}
                {row("ls-add-link", link)}
            </div>
        </Show>
    }
}

#[component]
fn WorkSheets(
    form: WorkForm,
    acts: WorkActs,
    #[prop(into)] project: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ask_body = Signal::derive(move || {
        let key = if project.get() {
            "psp-ask-body"
        } else {
            "ls-ask-body"
        };
        t(ui.lang.get(), key, None)
    });
    let of = choosers();
    let add = move || {
        let link = Callback::new(move |()| {
            form.adding.set(false);
            form.link.set(String::new());
            form.linking.set(true);
        });
        view! {
            <ChooserInputs form=form acts=acts of=of />
            <Sheet open=form.adding title=tr("ls-add-title") form=true>
                <ListCard>
                    <ListRow title=tr("ls-take-photo") end=RowEnd::Chevron on_click=press(of.camera) />
                    <ListRow title=tr("ls-choose-photo") end=RowEnd::Chevron on_click=press(of.pictures) />
                    <ListRow title=tr("ls-choose-file") end=RowEnd::Chevron on_click=press(of.any) />
                    <ListRow title=tr("ls-add-link") end=RowEnd::Chevron on_click=link />
                </ListCard>
            </Sheet>
        }
    };
    let add_link = Callback::new(move |()| {
        let to = link_for(&form.link.get_untracked())
            .filter(|l| l.starts_with("https://") && is_safe_link(l) && l.len() <= 2000);
        let Some(to) = to else {
            return form.link_wrong.set(true);
        };
        form.linking.set(false);
        acts.link.run(Attached {
            name: Some(link_name(&to)),
            link: Some(to),
            ..Attached::default()
        });
    });
    Effect::new(move |_| {
        form.link.track();
        form.link_wrong.set(false);
    });
    let wrong = Signal::derive(move || {
        form.link_wrong
            .get()
            .then(|| t(ui.lang.get(), "ls-link-wrong", None))
    });
    view! {
        {phone.then(add)}
        <Sheet open=form.linking title=tr("ls-add-link") form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.linking.set(false)) />
                <Button label=tr("rt-add") on_click=add_link />
            }.into_any())>
            <TextField label=tr("own-link") value=form.link inputmode="url" autocomplete="off" error=wrong />
        </Sheet>
        <Sheet open=form.asking title=tr("ls-ask") body=ask_body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ls-not-yet") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.asking.set(false)) />
                <Button label=tr("ls-hand-in") on_click=Callback::new(move |()| { form.asking.set(false); acts.hand_in.run(()) }) />
            }.into_any())>
            ""
        </Sheet>
    }
}

/// "Done, Sat 12 Dec, 10:02", or when it was handed in and by whom, over someone's work.
pub fn over_work(lang: Lang, l: &wameedh_supa::learning::TaskLine, by: Option<&str>) -> String {
    match l.state {
        State::Done => done(lang, l.done_at.as_deref()),
        _ => match (by, l.at.as_deref()) {
            (Some(by), Some(at)) => say(
                lang,
                if l.late { "hi-late-by" } else { "hi-by" },
                [
                    ("name", by.to_string()),
                    ("when", super::task_words::moment(lang, at)),
                ],
            ),
            _ => handed(lang, l.at.as_deref(), l.late),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(s: &str) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn says_how_far_a_file_is() {
        assert_eq!(bare(&so_far(Lang::En, 8_000_000, 40)), "3.2 of 8 MB");
        assert_eq!(bare(&so_far(Lang::Fr, 8_000_000, 40)), "3,2 sur 8 Mo");
        assert_eq!(bare(&so_far(Lang::En, 80_000, 50)), "40 of 80 KB");
        assert_eq!(
            bare(&over(Lang::En, "recording.mp4", 100_000_000)),
            "recording.mp4 is over 100 MB. Share a Drive link instead. Error F-\u{2060}413"
        );
    }
}
