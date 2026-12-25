//! Emails to the people picked in a list (P2.18). They wait in the club's queue, which this
//! page empties a few at a time and keeps emptying while another page is open.

use super::{Nav, Screen};
use crate::app::Ui;
use crate::screens::email_people::{EmailPage, EmailState, Look, To, told};
use crate::shared::drive::send_percent;
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::email_people::{Letter, SentEmail};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose people are written to.
    pub open: RwSignal<Option<String>>,
    /// Opened from its address: nobody is picked, what was sent is there.
    pub open_for: Callback<Option<String>>,
    /// From a list: the people picked in it.
    pub write: Callback<To>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(EmailState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.people_emails_sent(&s, Some(&workshop)).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.emails.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Vec<SentEmail>>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        if let Some(w) = open.get_untracked() {
            leptos::task::spawn_local(read(w));
        }
    };
    // A file no email went with doesn't stay on the Drive.
    let tidy = move |id: String| {
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                let _ = supa.tidy_email_files(&s, &[id]).await;
            }
        });
    };
    let drop_file = move || {
        let id = look.file.with_untracked(|f| f.as_ref()?.id.clone());
        look.file.set(None);
        if let Some(id) = id {
            tidy(id);
        }
    };
    // Which file is on its way: one taken off or replaced meanwhile isn't this email's.
    let sending_file = StoredValue::new(0u32);
    let on_file = Callback::new(move |file: web_sys::File| {
        let turn = sending_file.get_value() + 1;
        sending_file.set_value(turn);
        let still =
            move || sending_file.get_value() == turn && look.file.with_untracked(Option::is_some);
        leptos::task::spawn_local(async move {
            let on_way = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let say = |c: ErrorCode| c.as_str().to_string();
                let url = supa
                    .email_file_link(&s, &file.name(), &file.type_(), file.size() as u64)
                    .await
                    .map_err(say)?;
                let progress = move |p| {
                    if still() {
                        look.file.update(|f| {
                            if let Some(f) = f {
                                f.going = Some(p);
                            }
                        });
                    }
                };
                let id = send_percent(&url, &file, progress).await?;
                supa.finish_email_file(&s, &id).await.map_err(say)
            };
            let got: Result<String, String> = on_way.await;
            if !still() {
                if let Ok(id) = got {
                    tidy(id);
                }
                return;
            }
            look.file.update(|f| {
                if let Some(f) = f {
                    f.going = None;
                    match got {
                        Ok(id) => f.id = Some(id),
                        Err(code) => f.failed = Some(code),
                    }
                }
            });
        });
    });
    let on_off = Callback::new(move |()| drop_file());
    let open_for = Callback::new(move |w: Option<String>| {
        drop_file();
        look.clear();
        state.set(EmailState::Loading);
        loaded_at.set(None);
        open.set(w);
        load();
    });
    let write = Callback::new(move |to: To| {
        open_for.run(Some(to.workshop.clone()));
        look.to.set(to);
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now {
            load();
        }
        now
    });

    let failed = move |w: &str, key: &'static str, code: ErrorCode| {
        if is_open(w) {
            look.failed.set(Some((key, code.as_str().to_string())));
        }
    };
    // The queue, a few emails at a time. What is left when the app closes goes out in the
    // morning.
    let empty_queue = move |workshop: String, all: u32| async move {
        let me = untrack(user);
        let mut gone = 0;
        let shown = |n: Option<u32>| {
            if is_open(&workshop) {
                look.going.set(n.map(|n| (n.min(all), all)));
            }
        };
        shown(Some(0));
        loop {
            let turn = match account.server() {
                Ok((supa, s)) => supa.send_queued_emails(&s).await,
                Err(code) => Err(code),
            };
            if untrack(user) != me {
                return;
            }
            match turn {
                Ok(t) if t.taken > 0 => {
                    gone += t.taken;
                    shown(Some(gone));
                }
                Ok(_) => break,
                Err(code) => {
                    failed(&workshop, "em-stopped", code);
                    break;
                }
            }
        }
        read(workshop.clone()).await;
        shown(None);
    };

    let on_send = Callback::new(move |()| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if look.sending.get_untracked() {
            return;
        }
        let lang = ui.lang.get_untracked();
        let to = look.to.get_untracked();
        let letter = Letter {
            workshop: Some(w.clone()),
            told: told(lang, &to),
            people: to.people.into_iter().map(|p| p.0).collect(),
            subject: look.subject.get_untracked().trim().to_string(),
            body: look.body.get_untracked().trim().to_string(),
            first_name: look.first_name.get_untracked(),
            lang: lang.tag().to_string(),
            file: look.file.with_untracked(|f| f.as_ref()?.id.clone()),
        };
        look.sending.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.email_people(&s, &letter).await,
                Err(code) => Err(code),
            };
            if is_open(&w) {
                look.sending.set(false);
            }
            match got {
                Ok(n) => {
                    if is_open(&w) {
                        // The email's now: leaving the page doesn't take it off the Drive.
                        look.file.set(None);
                        look.sent.set(Some(n));
                    }
                    empty_queue(w, n).await;
                }
                Err(code) => failed(&w, "em-not-sent", code),
            }
        });
    });
    let on_again = Callback::new(move |email: String| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let n = state.with_untracked(|s| match s {
            EmailState::Ready(all) => all
                .iter()
                .find(|e| e.id == email)
                .map_or(0, |e| e.emails.failed),
            _ => 0,
        });
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.retry_people_email(&s, &email).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(()) => empty_queue(w, n).await,
                Err(code) => failed(&w, "em-not-sent", code),
            }
        });
    });

    let screen = Screen::new(move |phone| {
        view! {
            <EmailPage state=state look=look offline=offline loaded_at=loaded_at phone=phone
                on_send=on_send on_file=on_file on_off=on_off on_again=on_again
                on_retry=Callback::new(move |()| { state.set(EmailState::Loading); load(); })
                on_back=Callback::new(move |()| open_for.run(None)) />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        write,
        screen,
    }
}
