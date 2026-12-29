//! P2.09 Message (80:831, PC 142:53342): to the accepted, to who is in, to who isn't yet,
//! or to one person; and what was sent before. Telegram comes with the club's bot.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::messages::{Audience, Messages, SentMessage};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, Select, SelectOption, Sheet, SkeletonRow,
    TextArea,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::shared::load::Load;

pub type MessagesState = Load<Messages>;

const CHOICES: [Audience; 5] = [
    Audience::Picked,
    Audience::Accepted,
    Audience::Present,
    Audience::NotYet,
    Audience::Person,
];

/// What is being written, kept while the page is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub to: RwSignal<String>,
    pub person: RwSignal<String>,
    /// The people ticked in the applications, when it opened from there.
    pub picked: RwSignal<Vec<String>>,
    pub body: RwSignal<String>,
    /// Send was pressed with nothing written.
    pub unwritten: RwSignal<bool>,
    pub sending: RwSignal<bool>,
    /// How many the last one reached.
    pub sent: RwSignal<Option<u32>>,
    pub failed: RwSignal<Option<String>>,
}

impl Look {
    pub fn new() -> Self {
        Look {
            to: RwSignal::new(Audience::Accepted.key().into()),
            person: RwSignal::new(String::new()),
            picked: RwSignal::new(Vec::new()),
            body: RwSignal::new(String::new()),
            unwritten: RwSignal::new(false),
            sending: RwSignal::new(false),
            sent: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.to.set(Audience::Accepted.key().into());
        self.person.set(String::new());
        self.picked.set(Vec::new());
        self.body.set(String::new());
        self.unwritten.set(false);
        self.sending.set(false);
        self.sent.set(None);
        self.failed.set(None);
    }

    pub fn audience(&self) -> Audience {
        let key = self.to.get();
        CHOICES
            .into_iter()
            .find(|c| c.key() == key)
            .unwrap_or_default()
    }
}

fn with(pairs: &[(&'static str, String)]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(*k, v.clone());
    }
    a
}

/// "Accepted, not checked in yet (3)".
pub fn choice(lang: Lang, m: &Messages, to: Audience, picked: usize) -> String {
    let key = match to {
        Audience::Accepted => "wms-accepted",
        Audience::Present => "wms-present",
        Audience::NotYet => "wms-not-yet",
        Audience::Person => return t(lang, "wms-person", None),
        Audience::Picked => {
            let mut a = FluentArgs::new();
            a.set("n", picked);
            return t(lang, "wms-picked", Some(&a));
        }
    };
    t(lang, key, Some(&with(&[("n", m.reaches(to).to_string())])))
}

/// "Session 2, Tue 9 Dec" for who is in or not yet; how many accepted don't know yet.
pub fn about(lang: Lang, m: &Messages, to: Audience) -> Option<String> {
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let session = m
        .session
        .as_ref()
        .filter(|_| matches!(to, Audience::Present | Audience::NotYet))
        .map(|s| {
            let day = s
                .day
                .as_deref()
                .and_then(Day::parse)
                .map(|d| d.short_with_weekday(lang));
            [
                Some(t(
                    lang,
                    "dr-session",
                    Some(&with(&[("n", s.n.to_string())])),
                )),
                day,
            ]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(comma)
        });
    let untold =
        (m.counts.untold > 0 && matches!(to, Audience::Accepted | Audience::NotYet)).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", m.counts.untold);
            t(lang, "wms-untold", Some(&a))
        });
    let parts: Vec<String> = [session, untold].into_iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.sentences())
}

/// "To all accepted, Mon 7 Dec, 18:00".
pub fn sent_title(lang: Lang, m: &SentMessage) -> String {
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let to = match m.audience {
        Audience::Accepted => t(lang, "wms-to-accepted", None),
        Audience::Present => t(lang, "wms-to-present", None),
        Audience::NotYet => t(lang, "wms-to-not-yet", None),
        Audience::Picked => t(lang, "wms-to-picked", None),
        Audience::Person => match &m.to {
            Some(name) => t(lang, "wms-to-one", Some(&with(&[("name", name.clone())]))),
            None => t(lang, "wms-to-gone", None),
        },
    };
    let day =
        m.at.get(..10)
            .and_then(Day::parse)
            .map(|d| d.short_with_weekday(lang));
    let time = m.at.get(11..16).map(str::to_string);
    [Some(to), day, time]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(comma)
}

#[component]
pub fn MessagesPage(
    #[prop(into)] state: Signal<MessagesState>,
    look: Look,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    on_send: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let all = Memo::new(move |_| match state.get() {
        Load::Ready(m) => m,
        _ => Messages::default(),
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        let picked = look.picked.with(Vec::len);
        all.with(|m| {
            CHOICES
                .into_iter()
                .filter(|c| *c != Audience::Person || !m.people.is_empty())
                .filter(|c| *c != Audience::Picked || picked > 0)
                .map(|c| SelectOption {
                    value: c.key().into(),
                    label: choice(lang, m, c, picked),
                })
                .collect::<Vec<_>>()
        })
    });
    let people = Signal::derive(move || {
        all.with(|m| {
            m.people
                .iter()
                .map(|p| SelectOption {
                    value: p.id.clone(),
                    label: p.name.clone(),
                })
                .collect::<Vec<_>>()
        })
    });
    let one = Memo::new(move |_| look.audience() == Audience::Person);
    let reaches = Memo::new(move |_| {
        if one.get() {
            u32::from(!look.person.with(String::is_empty))
        } else if look.audience() == Audience::Picked {
            look.picked.with(Vec::len) as u32
        } else {
            all.with(|m| m.reaches(look.audience()))
        }
    });
    let empty = move || look.body.with(|b| b.trim().is_empty());
    let unwritten = Signal::derive(move || {
        (look.unwritten.get() && empty()).then(|| t(ui.lang.get(), "wms-write", None))
    });
    let under = move || all.with(|m| about(ui.lang.get(), m, look.audience()));
    let send = Signal::derive(move || {
        let mut a = FluentArgs::new();
        let n = reaches.get();
        a.set("n", n);
        t(
            ui.lang.get(),
            if n == 0 { "wms-send" } else { "wms-send-n" },
            Some(&a),
        )
    });
    let press = Callback::new(move |()| {
        look.unwritten.set(true);
        if !empty() {
            on_send.run(());
        }
    });
    let note = move || {
        let lang = ui.lang.get();
        if let Some(code) = look.failed.get() {
            let words = t(lang, "wms-not-sent", Some(&with(&[("code", code)])));
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                    </p>
                }
                .into_any(),
            );
        }
        if let Some(n) = look.sent.get() {
            let mut a = FluentArgs::new();
            a.set("n", n);
            let words = t(lang, "wms-sent-n", Some(&a));
            return Some(
                view! {
                    <p class="form-message form-message-success t-label-regular" role="status">
                        <IconView icon=Icon::Check size=18 /><span>{words}</span>
                    </p>
                }
                .into_any(),
            );
        }
        (reaches.get() == 0 && !one.get()).then(|| {
            view! {
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Alert size=18 /><span>{t(lang, "wms-nobody", None)}</span>
                </p>
            }
            .into_any()
        })
    };
    let opened = RwSignal::new(false);
    let shown = RwSignal::new(None::<SentMessage>);
    let button = move || {
        view! {
            <Button label=send kind=ButtonKind::Primary busy=look.sending
                disabled=Signal::derive(move || reaches.get() == 0 || offline.get())
                on_click=press />
        }
    };
    let sent = move || {
        let lang = ui.lang.get();
        let list = all.with(|m| m.sent.clone());
        (!list.is_empty()).then(|| view! {
            <section class="wms-sent">
                <h2 class="t-headline">{t(lang, "wms-sent", None)}</h2>
                <ListCard>
                    {list.into_iter().map(|m| {
                        let title = sent_title(lang, &m);
                        let first = m.body.lines().next().unwrap_or_default().to_string();
                        view! {
                            <ListRow title=title caption=first end=RowEnd::Chevron
                                on_click=Callback::new(move |()| { shown.set(Some(m.clone())); opened.set(true); }) />
                        }
                    }).collect_view()}
                </ListCard>
            </section>
        })
    };
    let may = Memo::new(move |_| all.with(|m| m.may_send));
    let form = move || {
        view! {
            {note}
            <div class="wms-to">
                <Select label=tr("wms-to") options=options value=look.to />
                {move || under().map(|u| view! { <p class="wms-about t-caption">{u}</p> })}
            </div>
            <Show when=move || one.get()>
                <Select label=tr("wms-who") options=people value=look.person search=tr("wms-find") />
            </Show>
            <TextArea label=tr("wms-body") value=look.body error=unwritten />
        }
    };
    view! {
        <div class="wm mw" class:wm-phone=phone>
            <Head title=tr("wms-title") on_back=on_back phone=phone />
            {move || offline.get().then(|| offline_line(ui.lang.get(), loaded_at.get()))}
            {move || match state.get() {
                Load::Loading => Some(view! {
                    <div class="wm-loading">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }.into_any()),
                Load::Error(code) => Some(not_loaded(ui.lang.get(), "wms-error", code, on_retry)),
                Load::Ready(_) => None,
            }}
            <Show when=move || ready.get() && may.get()>{form()}</Show>
            <Show when=move || ready.get()>{sent}</Show>
            <Show when=move || ready.get() && may.get()>
                {if phone { view! { <div class="at-foot">{button()}</div> }.into_any() } else { view! { <div class="wms-go">{button()}</div> }.into_any() }}
            </Show>
            <Show when=move || ready.get() && !may.get() && all.with(|m| m.sent.is_empty())>
                <p class="mw-line t-body">{tr("wms-none")}</p>
            </Show>
            <Sheet open=opened title=Signal::derive(move || shown.get().map(|m| sent_title(ui.lang.get(), &m)).unwrap_or_default())
                actions=Box::new(move || view! {
                    <Button label=tr("card-close") kind=ButtonKind::Secondary on_click=Callback::new(move |()| opened.set(false)) />
                }.into_any())>
                {move || shown.get().map(|m| {
                    let lang = ui.lang.get();
                    let mut a = FluentArgs::new();
                    a.set("n", m.reached);
                    let line: Vec<String> = [
                        Some(t(lang, "wms-reached", Some(&a))),
                        m.by.clone().map(|by| t(lang, "wms-by", Some(&with(&[("name", by)])))),
                    ].into_iter().flatten().collect();
                    view! {
                        <p class="wms-words t-body" dir="auto">{m.body.clone()}</p>
                        <p class="wms-about t-caption">{line.sentences()}</p>
                    }
                })}
            </Sheet>
        </div>
    }
}

#[cfg(debug_assertions)]
#[component]
pub fn MessagesPreview(state: String) -> impl IntoView {
    use wameedh_supa::messages::{About, Counts, Reader};
    let ui = expect_context::<Ui>();
    let look = Look::new();
    let ar = ui.lang.get_untracked() == Lang::Ar;
    let words = if ar {
        "تبدأ الحصة 1 بعد 10 دقائق في A103. اللوحات على الطاولة قرب الباب."
    } else {
        "Session 1 starts in 10 minutes in A103. Boards are on the table by the door."
    };
    if !matches!(state.as_str(), "empty" | "sent" | "readonly") {
        look.body.set(words.into());
    }
    look.to.set(
        match state.as_str() {
            "one" => Audience::Person,
            "picked" => Audience::Picked,
            "untold" => Audience::Accepted,
            _ => Audience::NotYet,
        }
        .key()
        .into(),
    );
    look.unwritten.set(state == "empty");
    look.sending.set(state == "sending");
    look.sent.set((state == "sent").then_some(3));
    look.failed
        .set((state == "notsent").then(|| "D-503".into()));
    if state == "picked" {
        look.picked.set(vec![String::new(); 5]);
    }
    if state == "one" {
        look.person.set("u1".into());
    }
    let nobody = state == "nobody";
    let k = state.clone();
    let now = Signal::derive(move || match k.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(Messages {
            id: "w".into(),
            name: "Embedded Systems".into(),
            may_send: k != "readonly",
            session: Some(About {
                id: "s1".into(),
                n: 1,
                day: Some("2026-12-08".into()),
                starts: Some("14:00".into()),
            }),
            counts: Counts {
                accepted: 24,
                untold: if k == "untold" { 5 } else { 0 },
                present: 21,
                not_yet: if nobody { 0 } else { 3 },
            },
            people: vec![Reader {
                id: "u1".into(),
                name: if ar {
                    "سارة مزيان"
                } else {
                    "Sara Meziane"
                }
                .into(),
                status: "accepted".into(),
            }],
            sent: vec![SentMessage {
                id: "m1".into(),
                audience: Audience::Accepted,
                body: if ar {
                    "أحضروا حاسوبًا مثبتًا عليه STM32CubeIDE."
                } else {
                    "Bring a laptop with STM32CubeIDE installed."
                }
                .into(),
                reached: 24,
                at: "2026-12-07T18:00".into(),
                to: None,
                by: Some("Rayan Haddad".into()),
                session: None,
            }],
        }),
    });
    let offline = state == "offline";
    crate::screens::door::sample::framed("workshop-management", move |phone| {
        view! {
            <MessagesPage state=now look=look offline=Signal::stored(offline)
                loaded_at=Signal::stored(Some("09:40".to_string())) phone=phone
                on_send=Callback::new(|()| ()) on_retry=Callback::new(|()| ()) on_back=Callback::new(|()| ()) />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::messages::{About, Counts};

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn some() -> Messages {
        Messages {
            session: Some(About {
                n: 1,
                day: Some("2026-12-08".into()),
                ..About::default()
            }),
            counts: Counts {
                accepted: 24,
                untold: 5,
                present: 21,
                not_yet: 3,
            },
            ..Messages::default()
        }
    }

    #[test]
    fn who_it_goes_to() {
        let m = some();
        assert_eq!(
            plain(choice(Lang::En, &m, Audience::NotYet, 0)),
            "Accepted, not checked in yet (3)"
        );
        assert_eq!(
            plain(about(Lang::En, &m, Audience::Present).unwrap_or_default()),
            "Session 1, Tue 8 Dec"
        );
        assert!(
            plain(about(Lang::En, &m, Audience::Accepted).unwrap_or_default()).starts_with("5 ")
        );
        assert_eq!(about(Lang::En, &m, Audience::Person), None);
        assert_eq!(
            plain(choice(Lang::En, &m, Audience::Picked, 5)),
            "The 5 you selected"
        );
    }

    #[test]
    fn what_was_sent() {
        let m = SentMessage {
            at: "2026-12-07T18:00".into(),
            ..SentMessage::default()
        };
        assert_eq!(
            plain(sent_title(Lang::En, &m)),
            "To all accepted, Mon 7 Dec, 18:00"
        );
    }
}
