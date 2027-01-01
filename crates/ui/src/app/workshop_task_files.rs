//! The files of tasks, hand-ins and teams' jobs: sent to the club's Drive as soon as they are
//! chosen, opened from a list, and to the Drive's trash once nothing has them.

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::learning::{TaskFile, Whose};
use wameedh_supa::session_content::Attached;

use super::session_files::pages_of;
use crate::screens::session_files::{ContentForm, Going, not_sent};
use crate::screens::task_words::say;
use crate::screens::workshop_task_files::name_of;
use crate::session::Account;
use crate::shared::drive::{open_file, open_link, send_percent};

/// Sends one; what it is then, with its id and how many pages it has.
pub async fn send(
    account: Account,
    of: (Whose, String),
    task: Option<String>,
    file: &web_sys::File,
    progress: impl Fn(u8) + 'static,
) -> Result<Attached, String> {
    let words = |c: ErrorCode| c.as_str().to_string();
    let pages = pages_of(file).await;
    let (supa, s) = account.server().map_err(words)?;
    let whose = of.0;
    let of = TaskFile {
        of,
        task,
        name: file.name(),
        mime: file.type_(),
        size: file.size() as u64,
    };
    let url = supa.workshop_task_file_link(&s, &of).await.map_err(words)?;
    let sent = send_percent(&url, file, progress).await?;
    let id = supa
        .finish_workshop_task_file(&s, whose, &sent)
        .await
        .map_err(words)?;
    Ok(Attached {
        file: Some(id),
        name: Some(of.name),
        mime: Some(of.mime),
        size: Some(of.size),
        pages,
        ..Attached::default()
    })
}

/// Those nothing has any more go to the trash; the server looks, so nothing in use can go.
pub fn tidy(account: Account, of: (Whose, String), files: Vec<String>) {
    if files.is_empty() {
        return;
    }
    leptos::task::spawn_local(async move {
        if let Ok((supa, s)) = account.server() {
            let _ = supa.tidy_workshop_task_files(&s, &of, &files).await;
        }
    });
}

/// What an editor sent since it opened, for `tidy` once it closes.
#[derive(Clone, Copy)]
pub struct SentNow(StoredValue<Vec<String>>);

impl SentNow {
    pub fn new() -> Self {
        Self(StoredValue::new(Vec::new()))
    }

    pub fn add(self, id: String) {
        self.0.update_value(|v| v.push(id));
    }

    pub fn take(self) -> Vec<String> {
        self.0.try_update_value(std::mem::take).unwrap_or_default()
    }
}

/// Attaches to a task's or a job's form (P3.04, P3.06, P6.19). `of` is whose editor is open
/// now: a file that comes once it is closed goes to the trash.
pub fn attach(
    account: Account,
    form: ContentForm,
    of: impl Fn() -> Option<(Whose, String)> + Copy + Send + Sync + 'static,
    sent: SentNow,
) -> Callback<(u32, web_sys::File)> {
    let ui = expect_context::<crate::app::Ui>();
    Callback::new(move |(key, file): (u32, web_sys::File)| {
        let Some(w) = of() else { return };
        leptos::task::spawn_local(async move {
            let progress = move |p| {
                form.say(key, |r| r.going = Going::Sending(p));
            };
            match send(account, w.clone(), None, &file, progress).await {
                Ok(of) => {
                    let id = of.file.clone().unwrap_or_default();
                    let took = form.say(key, |r| {
                        r.of = of;
                        r.going = Going::There;
                    });
                    if took {
                        sent.0.update_value(|v| v.push(id));
                    } else {
                        tidy(account, w, vec![id]);
                    }
                }
                Err(code) => {
                    if form.say(key, |r| r.going = Going::NotSent) {
                        let said = not_sent(ui.lang.get_untracked(), &file.name(), &code);
                        form.failed.set(Some(said));
                    }
                }
            }
        });
    })
}

/// Opens a file or a link of a list. `whose` tasks it is of; none: a session's file.
pub fn opener(
    account: Account,
    whose: Option<Whose>,
    failed: impl Fn(Option<String>) + Send + Sync + Copy + 'static,
) -> Callback<Attached> {
    let ui = expect_context::<crate::app::Ui>();
    Callback::new(move |f: Attached| {
        if let Some(link) = &f.link {
            open_link(link);
            return;
        }
        let Some(id) = f.file.clone() else { return };
        failed(None);
        leptos::task::spawn_local(async move {
            let got = match (whose, account.server()) {
                // A visitor's too.
                (Some(Whose::Achievement), _) => match crate::session::supa() {
                    Some(supa) => {
                        let s = account.session.get_untracked();
                        supa.workshop_task_file(s.as_ref(), Whose::Achievement, &id)
                            .await
                    }
                    None => Err(ErrorCode::D503),
                },
                (Some(whose), Ok((supa, s))) => supa.workshop_task_file(&s, whose, &id).await,
                (None, Ok((supa, s))) => supa.session_file(&s, &id).await,
                (_, Err(code)) => Err(code),
            };
            match got {
                Ok(url) => open_file(&url, f.mime.as_deref()),
                Err(code) => {
                    let key = match code {
                        ErrorCode::F404 => "hi-file-gone",
                        _ => "hi-file-not",
                    };
                    let code = code.as_str().to_string();
                    let said = [("name", name_of(&f)), ("code", code)];
                    failed(Some(say(ui.lang.get_untracked(), key, said)));
                }
            }
        });
    })
}
