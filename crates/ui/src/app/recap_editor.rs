//! What the recap editor does (P8.09, P8.11): reads whose it is, sends a background to the
//! club's Drive, saves the screens. Opened from the Year recap page, which it goes back to.

use super::{Nav, Route, Screen, recap};
use crate::screens::recap_editor::{EditorActs, EditorLook, RecapEditor, Sending, Whose};
use crate::shared::drive::send_percent;
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::recap::{Back, Template};

/// The server takes no more (`server/src/recap.rs`).
const LIMIT: f64 = 20.0 * 1024.0 * 1024.0;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// A template, filled with this person's year.
    pub template: Callback<(i32, Template, String)>,
    /// One person's recap of a year.
    pub person: Callback<(i32, String)>,
    pub screen: Screen,
}

fn is_back(kind: &str) -> bool {
    matches!(
        kind,
        "image/png" | "image/jpeg" | "image/webp" | "video/mp4"
    )
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        route,
        ..
    } = nav;
    let look = EditorLook::new();
    // The year, whose facts, and the template when it is one.
    let asked = StoredValue::new((0, String::new(), None::<Template>));
    let turn = StoredValue::new(0_u32);
    let sent = StoredValue::new(false);
    let load = move || {
        turn.update_value(|t| *t += 1);
        let mine = turn.get_value();
        let (year, person, template) = asked.get_value();
        look.recap.set(Load::Loading);
        leptos::task::spawn_local(async move {
            let id = template.as_ref().map(|t| t.id.clone());
            let got = match account.server() {
                Ok((supa, s)) => supa.recap_of(&s, &person, year, id.as_deref()).await,
                Err(code) => Err(code),
            };
            if turn.try_get_value() != Some(mine) {
                return;
            }
            if let (Ok(r), None) = (&got, &template) {
                look.show(
                    Whose::Person {
                        id: person,
                        name: r.name.clone(),
                        posted: r.posted.clone(),
                    },
                    r.screens.clone(),
                );
            }
            look.recap.set(got.into());
        });
    };
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // Another account signs in: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            look.was.set(look.screens.get_untracked());
            look.open.set(false);
            look.whose.set(None);
            look.recap.set(Load::Loading);
        }
        who
    });
    let file = Callback::new(move |(screen, f): (String, web_sys::File)| {
        turn.update_value(|t| *t += 1);
        let mine = turn.get_value();
        let still = move || turn.try_get_value() == Some(mine);
        let name = f.name();
        let bad = {
            let name = name.clone();
            move |code: &str| look.sending.set(Sending::Failed(name.clone(), code.into()))
        };
        if !is_back(&f.type_()) {
            return bad("F-415");
        }
        if f.size() > LIMIT {
            return bad("F-413");
        }
        look.sending.set(Sending::Going(0));
        leptos::task::spawn_local(async move {
            let got: Result<String, String> = async {
                let code = |c: ErrorCode| c.as_str().to_string();
                let (supa, s) = account.server().map_err(code)?;
                let link = supa
                    .recap_back_link(&s, &f.type_(), f.size() as u64)
                    .await
                    .map_err(code)?;
                let id = send_percent(&link, &f, move |p| {
                    if still() {
                        look.sending.set(Sending::Going(p));
                    }
                })
                .await?;
                supa.finish_recap_back(&s, &id, &name).await.map_err(code)
            }
            .await;
            // Sent, whether it is still wanted or not: what no recap shows is tidied later.
            sent.set_value(true);
            if !still() {
                return;
            }
            match got {
                Ok(id) => {
                    let video = f.type_().starts_with("video/");
                    look.recap.update(|r| {
                        if let Load::Ready(r) = r {
                            r.files.insert(id.clone(), Back { name, video });
                        }
                    });
                    look.change_screen(&screen, |s| {
                        s.back = "file".into();
                        s.file = Some(id);
                    });
                    look.sending.set(Sending::No);
                }
                Err(code) => bad(&code),
            }
        });
    });
    let tidy = move || {
        if !sent.get_value() {
            return;
        }
        sent.set_value(false);
        after_undo(
            move || !look.open.get_untracked() && !look.saving.get_untracked(),
            move || {
                leptos::task::spawn_local(async move {
                    if let Ok((supa, s)) = account.server() {
                        let _ = supa.tidy_recap_backs(&s).await;
                    }
                });
            },
        );
    };
    let save = Callback::new(move |()| {
        if look.saving.get_untracked() || !look.complete() {
            return;
        }
        let screens = look.screens.get_untracked();
        let Some(whose) = look.whose.get_untracked() else {
            return;
        };
        let (year, ..) = asked.get_value();
        look.saving.set(true);
        look.failed.set(None);
        look.added.set(None);
        leptos::task::spawn_local(async move {
            let got = match (account.server(), &whose) {
                (Ok((supa, s)), Whose::Template(t)) => {
                    supa.recap_template_save(&s, &t.id, &screens).await
                }
                (Ok((supa, s)), Whose::Person { id, .. }) => {
                    supa.recap_edit(&s, id, year, Some(&screens)).await
                }
                (Err(code), _) => Err(code),
            };
            look.saving.set(false);
            match got {
                Ok(()) => {
                    look.was.set(screens);
                    look.tried.set(false);
                    look.saved.set(true);
                    look.recap.update(|r| {
                        if let Load::Ready(r) = r {
                            r.edited = matches!(whose, Whose::Person { .. });
                        }
                    });
                }
                Err(code) => look.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let reset = Callback::new(move |()| {
        let Some(Whose::Person { id, .. }) = look.whose.get_untracked() else {
            return;
        };
        if look.saving.get_untracked() {
            return;
        }
        let (year, ..) = asked.get_value();
        look.saving.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.recap_edit(&s, &id, year, None).await,
                Err(code) => Err(code),
            };
            look.saving.set(false);
            look.resetting.set(false);
            match got {
                Ok(()) => load(),
                Err(code) => look.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let acts = EditorActs {
        save,
        file,
        reset,
        retry: Callback::new(move |()| load()),
        back: Callback::new(move |()| {
            turn.update_value(|t| *t += 1);
            tidy();
            if route.get_untracked() == Route::RecapEditor {
                route.set(Route::RecapAdmin);
            }
        }),
    };
    let pictures = recap::pictures(nav);
    let screen = move |phone: bool| {
        view! { <RecapEditor look=look acts=acts pictures=pictures offline=offline phone=phone /> }
    };
    Section {
        template: Callback::new(move |(year, t, person): (i32, Template, String)| {
            asked.set_value((year, person, Some(t.clone())));
            let screens = t.screens.clone();
            look.show(Whose::Template(t), screens);
            route.set(Route::RecapEditor);
            load();
        }),
        person: Callback::new(move |(year, person): (i32, String)| {
            asked.set_value((year, person.clone(), None));
            look.show(
                Whose::Person {
                    id: person,
                    name: String::new(),
                    posted: None,
                },
                Vec::new(),
            );
            route.set(Route::RecapEditor);
            load();
        }),
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}

#[cfg(test)]
mod tests {
    use super::is_back;

    #[test]
    fn only_these_files_are_backgrounds() {
        assert!(is_back("image/webp") && is_back("video/mp4") && is_back("image/jpeg"));
        assert!(!is_back("image/heic") && !is_back("video/quicktime") && !is_back(""));
    }
}
