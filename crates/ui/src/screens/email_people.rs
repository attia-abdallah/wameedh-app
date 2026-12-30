//! P2.18 Email people (R27; phone 85:3144, PC 85:3009, sent 85:3182, Gmail's day over
//! 85:3212): one email to each of the people picked in a list, from the club's Gmail. What
//! was sent before is under it, with what Gmail didn't take.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::email_people::SentEmail;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, Sheet, SkeletonRow, Switch, TextArea, TextField,
    UploadRow, UploadState, stopped, too_large,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::screens::handover::day_with_weekday;
use crate::shared::load::Load;

pub type EmailState = Load<Vec<SentEmail>>;

/// The club's address, that they are sent from.
const FROM: &str = "wameedh.sc@gmail.com";

/// Who a list hands over: the workshop, the people and how the list calls them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct To {
    pub workshop: String,
    /// Their accounts, and their names.
    pub people: Vec<(String, String)>,
    /// "accepted, IG 2": what the list was filtered by. Empty when they were ticked.
    pub filter: String,
}

/// How big its file may be; the server refuses more.
pub const FILE_MB: u32 = 5;

/// The file that goes with it, on its way to the club's Drive or there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attached {
    pub name: String,
    pub size: u64,
    /// How far it is, 0 to 100.
    pub going: Option<u8>,
    /// Once the server has it.
    pub id: Option<String>,
    /// The code that stopped it.
    pub failed: Option<String>,
}

/// What is being written, kept while the page is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub to: RwSignal<To>,
    pub subject: RwSignal<String>,
    pub body: RwSignal<String>,
    pub first_name: RwSignal<bool>,
    pub file: RwSignal<Option<Attached>>,
    /// Send was pressed: an empty subject or message says so.
    pub pressed: RwSignal<bool>,
    pub sending: RwSignal<bool>,
    /// How many of how many went, while the page empties the queue.
    pub going: RwSignal<Option<(u32, u32)>>,
    /// How many the last one was for.
    pub sent: RwSignal<Option<u32>>,
    pub failed: RwSignal<Option<(&'static str, String)>>,
}

impl Look {
    pub fn new() -> Self {
        Look {
            to: RwSignal::new(To::default()),
            subject: RwSignal::new(String::new()),
            body: RwSignal::new(String::new()),
            first_name: RwSignal::new(true),
            file: RwSignal::new(None),
            pressed: RwSignal::new(false),
            sending: RwSignal::new(false),
            going: RwSignal::new(None),
            sent: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.to.set(To::default());
        self.subject.set(String::new());
        self.body.set(String::new());
        self.first_name.set(true);
        self.file.set(None);
        self.pressed.set(false);
        self.sending.set(false);
        self.going.set(None);
        self.sent.set(None);
        self.failed.set(None);
    }
}

fn with(pairs: &[(&'static str, String)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, v.clone());
    }
    a
}

fn counted(lang: Lang, key: &str, n: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// "4 selected in Applications: Amina Belkacem, Sara Meziane", "By filter: accepted (30)".
pub fn to_line(lang: Lang, to: &To) -> String {
    let n = to.people.len().to_string();
    if !to.filter.is_empty() {
        return t(
            lang,
            "em-by-filter",
            Some(&with(&[("filter", to.filter.clone()), ("n", n)])),
        );
    }
    let names: Vec<&str> = to.people.iter().map(|p| p.1.as_str()).collect();
    let mut a = with(&[("names", names.join(comma(lang)))]);
    a.set("n", to.people.len());
    // More names than fit are behind the row.
    let key = if to.people.len() > 4 {
        "em-selected"
    } else {
        "em-selected-names"
    };
    t(lang, key, Some(&a))
}

/// As the list of what was sent calls them: "accepted, group A (30)", or their names.
pub fn told(lang: Lang, to: &To) -> String {
    let n = to.people.len();
    if !to.filter.is_empty() {
        return format!("{} ({n})", to.filter);
    }
    if n > 4 {
        return counted(lang, "act-people", n as u32);
    }
    let names: Vec<&str> = to.people.iter().map(|p| p.1.as_str()).collect();
    names.join(comma(lang))
}

/// "To: accepted, group A (30). Mon 7 Dec, 18:20".
fn sent_line(lang: Lang, e: &SentEmail) -> String {
    let (on, time) = e.at.split_once(' ').unwrap_or((&e.at, ""));
    let to = t(lang, "em-to-line", Some(&with(&[("to", e.told.clone())])));
    let day = if e.today {
        t(lang, "mg-today", None)
    } else {
        day_with_weekday(lang, on)
    };
    let at = format!("{day}{}{time}", comma(lang));
    [to, at].sentences().trim_end_matches('.').to_string()
}

/// What Gmail still has to take, or didn't: nothing when all went.
fn left(lang: Lang, e: &SentEmail) -> Option<String> {
    let m = &e.emails;
    if m.failed > 0 {
        return Some(counted(lang, "em-refused", m.failed));
    }
    if m.later > 0 {
        return Some(counted(lang, "em-later", m.later));
    }
    (m.waiting > 0).then(|| counted(lang, "em-waiting", m.waiting))
}

/// "Attach a file", then the file with how it goes.
#[component]
fn AttachFile(
    look: Look,
    #[prop(into)] offline: Signal<bool>,
    on_file: Callback<web_sys::File>,
    /// Taken off: the Drive needn't keep it.
    on_off: Callback<()>,
    /// Beside the button, or under the row.
    end: ViewFnOnce,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let input = NodeRef::<leptos::html::Input>::new();
    let kept = StoredValue::new_local(None::<web_sys::File>);
    let choose = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let send = move |f: web_sys::File| {
        let mut a = Attached {
            name: f.name(),
            size: f.size() as u64,
            going: Some(0),
            ..Attached::default()
        };
        if a.size > u64::from(FILE_MB) * 1_000_000 {
            a.going = None;
            a.failed = Some("F-413".into());
            look.file.set(Some(a));
            return;
        }
        look.file.set(Some(a));
        kept.set_value(Some(f.clone()));
        on_file.run(f);
    };
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let Some(f) = i.files().and_then(|f| f.get(0)) else {
            return;
        };
        // Picking the same file again must count as a change.
        i.set_value("");
        send(f);
    };
    let again = Callback::new(move |()| match kept.get_value() {
        Some(f) => send(f),
        None => choose.run(()),
    });
    let state = Signal::derive(move || {
        let lang = ui.lang.get();
        let a = look.file.get().unwrap_or_default();
        if let Some(p) = a.going {
            return UploadState::Uploading(p);
        }
        match a.failed.as_deref() {
            None => UploadState::Saved,
            Some("F-413") => UploadState::Failed {
                caption: too_large(lang, FILE_MB, None),
                retry: false,
            },
            Some("F-500") => UploadState::Failed {
                caption: stopped(lang),
                retry: true,
            },
            Some(code) => UploadState::Failed {
                caption: t(
                    lang,
                    "ap-file-failed",
                    Some(&with(&[("code", code.to_string())])),
                ),
                retry: false,
            },
        }
    });
    let name = Signal::derive(move || {
        look.file.with(|a| {
            a.as_ref().map_or_else(String::new, |a| {
                format!("{}, {:.1} MB", a.name, (a.size as f64 / 1e6).max(0.1))
            })
        })
    });
    let there = Memo::new(move |_| look.file.with(Option::is_some));
    // None yet, or one refused for good.
    let picks = Memo::new(move |_| {
        !there.get() || matches!(state.get(), UploadState::Failed { retry: false, .. })
    });
    let waits = move || {
        look.pressed.get()
            && look
                .file
                .with(|a| a.as_ref().is_some_and(|a| a.going.is_some()))
    };
    view! {
        <input type="file" hidden node_ref=input on:change=on_pick />
        <Show when=move || there.get()>
            <UploadRow name=name state=state on_retry=again on_remove=on_off />
        </Show>
        <Show when=waits>
            <p class="field-note t-caption field-note-error" role="alert">{move || t(ui.lang.get(), "em-file-wait", None)}</p>
        </Show>
        <div class="em-foot">
            <Show when=move || picks.get()>
                <Button label=Signal::derive(move || t(ui.lang.get(), "em-attach", None)) kind=ButtonKind::Quiet
                    disabled=offline on_click=choose />
            </Show>
            {end.run()}
        </div>
    }
}

#[component]
pub fn EmailPage(
    #[prop(into)] state: Signal<EmailState>,
    look: Look,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_send: Callback<()>,
    on_file: Callback<web_sys::File>,
    /// The file was taken off.
    on_off: Callback<()>,
    /// The emails of one that didn't go, again.
    on_again: Callback<String>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let n = Memo::new(move |_| look.to.with(|to| to.people.len() as u32));
    let line = Signal::derive(move || look.to.with(|to| to_line(ui.lang.get(), to)));
    let missing = move |what: RwSignal<String>, key: &'static str| {
        Signal::derive(move || {
            (look.pressed.get() && what.with(|w| w.trim().is_empty()))
                .then(|| t(ui.lang.get(), key, None))
        })
    };
    let names_open = RwSignal::new(false);
    let send = Signal::derive(move || {
        let lang = ui.lang.get();
        match n.get() {
            0 => t(lang, "em-send", None),
            n => counted(lang, "em-send-n", n),
        }
    });
    let press = Callback::new(move |()| {
        look.pressed.set(true);
        let blank = |w: RwSignal<String>| w.with_untracked(|w| w.trim().is_empty());
        // Its file is still on its way, or didn't get there: it says so under it.
        let waits = look
            .file
            .with_untracked(|f| f.as_ref().is_some_and(|f| f.id.is_none()));
        if !blank(look.subject) && !blank(look.body) && !waits {
            on_send.run(());
        }
    });
    let button = move || {
        view! {
            <Button label=send kind=ButtonKind::Primary busy=look.sending
                disabled=Signal::derive(move || n.get() == 0 || offline.get()) on_click=press />
        }
    };
    let says = move |class: &'static str, role: &'static str, icon: Icon, words: String| {
        view! {
            <p class=format!("form-message t-label-regular {class}") role=role>
                <IconView icon=icon size=18 /><span>{words}</span>
            </p>
        }
        .into_any()
    };
    let note = move || {
        let lang = ui.lang.get();
        if let Some((key, code)) = look.failed.get() {
            let words = t(lang, key, Some(&with(&[("code", code)])));
            return Some(says("form-message-error", "alert", Icon::Alert, words));
        }
        if let Some((gone, all)) = look.going.get() {
            let mut a = FluentArgs::new();
            a.set("n", gone);
            a.set("all", all);
            return Some(says(
                "",
                "status",
                Icon::Send,
                t(lang, "em-going", Some(&a)),
            ));
        }
        if let Some(n) = look.sent.get() {
            // The newest is the one just sent: Gmail may have left some of it.
            let kept = state.with(|s| match s {
                Load::Ready(all) => all.first().and_then(|e| left(lang, e)),
                _ => None,
            });
            return Some(match kept {
                Some(words) => says("form-message-error", "alert", Icon::Alert, words),
                None => says(
                    "form-message-success",
                    "status",
                    Icon::Check,
                    counted(lang, "em-sent-n", n),
                ),
            });
        }
        (n.get() == 0).then(|| says("", "status", Icon::Alert, t(lang, "em-nobody", None)))
    };
    let writing = Memo::new(move |_| look.sent.with(Option::is_none) && n.get() > 0);
    let to = move || {
        if phone {
            return view! {
                <div class="field">
                    <span class="field-label t-label">{tr("wms-to")}</span>
                    <button type="button" class="field-box field-select t-body" aria-haspopup="dialog"
                        on:click=move |_| names_open.set(true)>
                        <span class="field-input">{line}</span>
                        <IconView icon=Icon::ChevronDown size=20 />
                    </button>
                </div>
            }
            .into_any();
        }
        let many = look
            .to
            .with(|to| to.people.len() > 4 || !to.filter.is_empty());
        let show = Callback::new(move |()| names_open.set(true));
        view! {
            <div class="em-ends">
                <ListCard>
                    {if many {
                        view! { <ListRow title=tr("wms-to") end=RowEnd::Value(line) on_click=show /> }.into_any()
                    } else {
                        view! { <ListRow title=tr("wms-to") end=RowEnd::Value(line) /> }.into_any()
                    }}
                    <ListRow title=tr("em-from") end=RowEnd::Value(Signal::stored(FROM.to_string())) />
                </ListCard>
            </div>
        }
        .into_any()
    };
    let form = move || {
        view! {
            {to}
            <TextField label=tr("rs-subject") value=look.subject error=missing(look.subject, "em-no-subject") />
            <TextArea label=tr("rs-message") value=look.body error=missing(look.body, "wms-write") />
            <div class="rs-hold">
                <span class="em-first">
                    <span class="t-body">{tr("em-first-name")}</span>
                    <span class="wms-about t-caption">{tr("em-first-name-line")}</span>
                </span>
                <Switch on=look.first_name label=tr("em-first-name") />
            </div>
            <AttachFile look=look offline=offline on_file=on_file on_off=on_off
                end=(move || (!phone).then(button)).into() />
        }
    };
    let opened = RwSignal::new(false);
    let shown = RwSignal::new(None::<SentEmail>);
    let before = move || {
        let lang = ui.lang.get();
        let list = match state.get() {
            Load::Ready(l) => l,
            _ => Vec::new(),
        };
        (!list.is_empty()).then(|| {
            view! {
                <section class="wms-sent">
                    {writing.get().then(|| view! { <h2 class="t-headline">{t(lang, "wms-sent", None)}</h2> })}
                    <ListCard>
                        {list.into_iter().map(|e| {
                            let caption: Vec<String> =
                                [Some(sent_line(lang, &e)), left(lang, &e)].into_iter().flatten().collect();
                            view! {
                                <ListRow title=e.subject.clone() caption=caption.sentences() end=RowEnd::Chevron
                                    on_click=Callback::new(move |()| { shown.set(Some(e.clone())); opened.set(true); }) />
                            }
                        }).collect_view()}
                    </ListCard>
                </section>
            }
        })
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            <Head title=tr("em-title") on_back=on_back phone=phone />
            {move || offline.get().then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {note}
            <Show when=move || writing.get()>{form()}</Show>
            {move || match state.get() {
                Load::Loading => Some(view! {
                    <div class="wm-loading">{(0..2).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }.into_any()),
                Load::Error(code) if !writing.get() => Some(not_loaded(ui.lang.get(), "em-error", code, on_retry)),
                _ => None,
            }}
            {before}
            <Show when=move || writing.get() && phone><div class="at-foot">{button()}</div></Show>
            <Sheet open=names_open title=Signal::derive(move || counted(ui.lang.get(), "act-people", n.get()))
                actions=Box::new(move || view! {
                    <Button label=tr("card-close") kind=ButtonKind::Secondary on_click=Callback::new(move |()| names_open.set(false)) />
                }.into_any())>
                <ListCard>
                    {move || look.to.with(|to| to.people.iter().map(|p| view! {
                        <ListRow title=Signal::stored(p.1.clone()) end=RowEnd::Nothing />
                    }).collect_view())}
                </ListCard>
            </Sheet>
            <Sheet open=opened title=Signal::derive(move || shown.get().map(|e| e.subject).unwrap_or_default())
                actions=Box::new(move || view! {
                    {move || shown.get().filter(|e| e.emails.failed > 0).map(|e| view! {
                        <Button label=tr("em-again") kind=ButtonKind::Primary disabled=offline
                            on_click=Callback::new(move |()| { opened.set(false); on_again.run(e.id.clone()); }) />
                    })}
                    <Button label=tr("card-close") kind=ButtonKind::Secondary on_click=Callback::new(move |()| opened.set(false)) />
                }.into_any())>
                {move || shown.get().map(|e| {
                    let lang = ui.lang.get();
                    let line: Vec<String> = [
                        Some(sent_line(lang, &e)),
                        e.file.clone().map(|name| t(lang, "em-with-file", Some(&with(&[("name", name)])))),
                        e.by.clone().map(|by| t(lang, "wms-by", Some(&with(&[("name", by)])))),
                        left(lang, &e),
                    ].into_iter().flatten().collect();
                    view! {
                        <p class="wms-words t-body" dir="auto">{e.body.clone()}</p>
                        <p class="wms-about t-caption">{line.sentences()}</p>
                    }
                })}
            </Sheet>
        </div>
    }
}

#[cfg(debug_assertions)]
#[component]
pub fn EmailPreview(state: String) -> impl IntoView {
    use wameedh_supa::results::Emails;
    let look = Look::new();
    let is = |s: &str| state == s;
    let pc = crate::screens::shell::use_pc().get_untracked();
    let names = [
        "Amina Belkacem",
        "Sara Meziane",
        "Imane Cherif",
        "Walid Amrani",
    ];
    let one = |(i, n): (usize, &&str)| (format!("u{i}"), n.to_string());
    if pc && !is("filter") {
        look.to.set(To {
            people: names.iter().enumerate().map(one).collect(),
            ..To::default()
        });
        look.subject
            .set("Embedded Systems: one more thing before Tuesday".into());
        look.body.set("Hello,\n\nYou’re on the list for Embedded Systems. Before Tuesday, install STM32CubeIDE and bring your laptop charged. Boards are lent at the door.\n\nLina Kaci, for Wameedh".into());
    } else {
        look.to.set(To {
            people: names.iter().cycle().take(30).enumerate().map(one).collect(),
            filter: "accepted, group A".into(),
            ..To::default()
        });
        look.subject.set("Embedded Systems: groups are out".into());
        look.body.set("Group A is in A103 with Lina Kaci and Dr. Samir Belaid. Your team and mentor are in the app.".into());
    }
    if let Some((going, failed)) = match state.as_str() {
        "file" => Some((None, None)),
        "uploading" => Some((Some(40), None)),
        "toobig" => Some((None, Some("F-413"))),
        "stopped" => Some((None, Some("F-500"))),
        _ => None,
    } {
        look.file.set(Some(Attached {
            name: "Setup guide.pdf".into(),
            size: if failed == Some("F-413") {
                7_400_000
            } else {
                2_400_000
            },
            going,
            id: (going.is_none() && failed.is_none()).then(|| "f1".into()),
            failed: failed.map(Into::into),
        }));
        look.pressed.set(is("uploading"));
    }
    if is("nobody") {
        look.to.set(To::default());
    }
    if is("empty") {
        look.subject.set(String::new());
        look.pressed.set(true);
    }
    look.sending.set(is("sending"));
    look.going.set(is("going").then_some((10, 30)));
    look.sent
        .set(matches!(state.as_str(), "sent" | "limit" | "refused" | "going").then_some(30));
    look.failed
        .set(is("notsent").then(|| ("em-not-sent", "D-503".to_string())));
    let k = state.clone();
    let now = Signal::derive(move || {
        match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "sent" | "limit" | "refused" | "going" | "before" => Load::Ready(vec![SentEmail {
            id: "e1".into(),
            subject: "Embedded Systems: groups are out".into(),
            body: "Group A is in A103 with Lina Kaci and Dr. Samir Belaid. Your team and mentor are in the app.".into(),
            told: "accepted, group A (30)".into(),
            people: 30,
            by: Some("Lina Kaci".into()),
            at: "2026-12-07 18:20".into(),
            today: true,
            file: None,
            emails: match k.as_str() {
                "limit" => Emails { later: 12, sent: 18, ..Emails::default() },
                "refused" => Emails { failed: 2, sent: 28, ..Emails::default() },
                "going" => Emails { waiting: 20, sent: 10, ..Emails::default() },
                _ => Emails { sent: 30, ..Emails::default() },
            },
        }]),
        _ => Load::Ready(Vec::new()),
    }
    });
    if is("error") {
        look.to.set(To::default());
    }
    let offline = is("offline");
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <EmailPage state=now look=look offline=Signal::stored(offline)
                loaded_at=Signal::stored(Some("09:40".to_string())) phone=phone
                on_send=Callback::new(|()| ()) on_file=Callback::new(|_| ()) on_off=Callback::new(|()| ()) on_again=Callback::new(|_| ())
                on_retry=Callback::new(|()| ()) on_back=Callback::new(|()| ()) />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn to(n: usize, filter: &str) -> To {
        To {
            people: (0..n).map(|i| (i.to_string(), format!("P{i}"))).collect(),
            filter: filter.into(),
            ..To::default()
        }
    }

    #[test]
    fn says_who_it_goes_to() {
        let line = |to: &To| plain(to_line(Lang::En, to));
        assert_eq!(line(&to(2, "")), "2 selected in Applications: P0, P1");
        assert_eq!(line(&to(6, "")), "6 selected in Applications");
        assert_eq!(
            line(&to(30, "accepted, group A")),
            "By filter: accepted, group A (30)"
        );
        assert_eq!(told(Lang::En, &to(2, "")), "P0, P1");
        assert_eq!(told(Lang::En, &to(30, "accepted")), "accepted (30)");
    }

    #[test]
    fn says_what_gmail_left() {
        use wameedh_supa::results::Emails;
        let mut e = SentEmail {
            told: "accepted (30)".into(),
            at: "2026-12-07 18:20".into(),
            ..SentEmail::default()
        };
        assert_eq!(left(Lang::En, &e), None);
        assert!(plain(sent_line(Lang::En, &e)).starts_with("To: accepted (30). Mon 7 Dec"));
        e.emails = Emails {
            failed: 2,
            later: 3,
            ..Emails::default()
        };
        assert_eq!(
            left(Lang::En, &e).map(plain).as_deref(),
            Some("2 emails weren’t sent. Error N-\u{2060}500")
        );
    }
}
