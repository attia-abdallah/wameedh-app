//! The files of tickets, meetings and the fields admins fill in: sending one to the club's
//! Drive, opening one, and clearing those sent and then taken off.

use leptos::prelude::*;
use wameedh_core::ErrorCode;

use crate::screens::contact_form::Sent;
use crate::screens::ticket_files::{Files, One, SendFile};
use crate::screens::video::save_original;
use crate::session::Account;
use crate::shared::drive::send_percent;

/// These, and any that nothing has any more, go to the trash.
pub fn tidy(account: Account, ids: Vec<String>) {
    leptos::task::spawn_local(async move {
        if let Ok((supa, s)) = account.server() {
            // What stays behind goes with the next that is sent.
            let _ = supa.tidy_task_files(&s, &ids).await;
        }
    });
}

/// What was sent and then taken off goes to the trash.
pub fn sweep(account: Account, loose: RwSignal<Vec<String>>) {
    Effect::new(move |_| {
        let ids = loose.get();
        if !ids.is_empty() {
            loose.set(Vec::new());
            tidy(account, ids);
        }
    });
}

/// Sends a file picked in a `Files`, saying there how far it is or why it didn't go.
pub fn sender(account: Account) -> SendFile {
    Callback::new(move |(files, o, file): (Files, One, web_sys::File)| {
        leptos::task::spawn_local(async move {
            let on_way = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let say = |c: ErrorCode| c.as_str().to_string();
                let kind = match file.type_() {
                    k if k.is_empty() => "application/octet-stream".to_string(),
                    k => k,
                };
                let url = supa
                    .task_file_link(&s, &file.name(), &kind, file.size() as u64)
                    .await
                    .map_err(say)?;
                let progress = move |p| {
                    if files.has(o) {
                        o.sent.update(|s| s.going = Some(p));
                    }
                };
                let id = send_percent(&url, &file, progress).await?;
                supa.finish_task_file(&s, &id).await.map_err(say)
            };
            let got: Result<String, String> = on_way.await;
            if !files.has(o) {
                if let Ok(id) = got {
                    tidy(account, vec![id]);
                }
                return;
            }
            o.sent.update(|s: &mut Sent| {
                s.going = None;
                match got {
                    Ok(id) => s.id = Some(id),
                    Err(code) => s.failed = Some(code),
                }
            });
        });
    })
}

/// Opens one, or says why it doesn't.
pub fn open(account: Account, file: String, failed: impl Fn(String) + 'static) {
    leptos::task::spawn_local(async move {
        let got = match account.server() {
            Ok((supa, s)) => supa.task_file(&s, &file).await,
            Err(code) => Err(code),
        };
        match got {
            Ok(url) => save_original(&url),
            Err(code) => failed(code.as_str().into()),
        }
    });
}
