//! Contacts (P7.04 to P7.06): the book of people and organisations, its search and groups,
//! the device's copy of it; a contact added, changed, shared, noted on or deleted; and the
//! groups the app admin makes.

use super::finder;
use super::tasks;
use super::{Nav, Screen};
use crate::screens::contact_form::Sending;
use crate::screens::contact_page::{Acts, Doing};
use crate::screens::contacts::{BookState, Contacts, Groups, Look};
use crate::screens::shell::Tool;
use crate::screens::video::save_original;
use crate::shared::drive::send_percent;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::contacts::{Book, Entry, ManagedGroup, Reader};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The contact open now, for its address.
    pub contact_open: RwSignal<Option<String>>,
    /// Opens one, or closes what is open; a form left half written keeps what it says.
    pub open_contact: Callback<Option<String>>,
    pub contacts_screen: Screen,
}

pub fn start(nav: Nav, tasks: tasks::Section) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let state = RwSignal::new(BookState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let groups = Groups::new();
    let doing = Doing::new();
    // An address's contact, until the book is read and tells which list it is in.
    let coming = RwSignal::new(None::<String>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // Reads the book; false when what shows isn't from now.
    let read = move || async move {
        let Some(id) = untrack(user) else {
            return false;
        };
        // What is shown stays while a newer copy is read.
        if !state.with_untracked(|b| matches!(b, BookState::Ready(_))) {
            state.set(BookState::Loading);
        }
        let got = match account.server() {
            Ok((supa, s)) => supa.contacts_book(&s).await,
            Err(code) => Err(code),
        };
        // Another account signed in meanwhile.
        if untrack(user).as_ref() != Some(&id) {
            return false;
        }
        let key = format!("wameedh.contacts.{id}");
        let from_device = got.is_err();
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Book>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
        !from_device
    };
    let load = move || {
        leptos::task::spawn_local(async move {
            read().await;
        })
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(BookState::Loading);
            look.clear();
            groups.close();
            doing.clear();
        }
        let open = pc_section.get() == "contacts" || phone_tool.get() == Some(Tool::Contacts);
        if open && who.is_some() {
            load();
        }
        who
    });

    Effect::new(move |_| {
        if let Some(id) = coming.get()
            && state.with(|b| matches!(b, BookState::Ready(_)))
        {
            coming.set(None);
            state.with_untracked(|b| {
                if let BookState::Ready(b) = b {
                    look.land(b, &id);
                }
            });
        }
    });
    let open_contact = Callback::new(move |id: Option<String>| {
        doing.form.open.set(false);
        look.pick(id.clone());
        coming.set(id);
    });

    let writes = move || {
        account.signed_in()
            && state.with(|b| match b {
                BookState::Ready(b) => {
                    b.manage.is_some()
                        || b.groups.iter().any(|g| g.write)
                        || b.entries.iter().any(|e| e.edit)
                }
                _ => false,
            })
    };
    finder::answer(account, doing.picker.finder, writes);

    // Changes what is shown of one contact, until the book is read again.
    let change = move |id: &str, f: &dyn Fn(&mut Entry)| {
        state.update(|b| {
            if let BookState::Ready(b) = b
                && let Some(e) = b.entries.iter_mut().find(|e| e.id == id)
            {
                f(e);
            }
        })
    };
    let save_entry = move |_: ()| {
        let form = doing.form;
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let (entry, notes) = form.written();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_contact(&s, &entry, &notes).await,
                Err(code) => Err(code),
            };
            let id = match got {
                Ok(id) => id,
                Err(code) => {
                    form.saving.set(false);
                    form.failed.set(Some(code.as_str().into()));
                    return;
                }
            };
            // Saved, and the book couldn't be read again: it shows what was written.
            if !read().await {
                state.update(|b| {
                    if let BookState::Ready(b) = b {
                        let old = b.entries.iter().position(|e| e.id == id);
                        let old = old.map(|i| b.entries.remove(i)).unwrap_or_default();
                        let now = Entry {
                            id: id.clone(),
                            edit: true,
                            mine: old.mine,
                            organisation: old.organisation,
                            added_by: old.added_by,
                            added_on: old.added_on,
                            notes: old.notes,
                            tickets: old.tickets,
                            ..entry.clone()
                        };
                        b.entries.insert(0, now);
                    }
                });
            }
            // Those it has are its own now.
            let has: Vec<_> = entry.parts.iter().filter_map(|p| p.file.clone()).collect();
            form.loose.update(|l| l.retain(|f| !has.contains(f)));
            form.saving.set(false);
            // Gone elsewhere meanwhile, it stays there.
            if form.open.get_untracked() {
                state.with_untracked(|b| {
                    if let BookState::Ready(b) = b {
                        look.land(b, &id);
                    }
                });
                look.saved.set(true);
            }
            form.end();
        });
    };
    let share = move |who: Vec<Reader>| {
        let picker = doing.picker;
        let id = doing.of.with_untracked(|e| e.id.clone());
        picker.saving.set(true);
        picker.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.share_contact(&s, &id, &who).await,
                Err(code) => Err(code),
            };
            picker.saving.set(false);
            match got {
                Ok(()) => {
                    picker.open.set(false);
                    change(&id, &|e| e.shared = who.clone());
                    load();
                }
                Err(code) => picker.failed.set(Some(code.as_str().into())),
            }
        });
    };
    let note = move |_: ()| {
        let id = doing.of.with_untracked(|e| e.id.clone());
        let body = doing.note.get_untracked();
        doing.note_saving.set(true);
        doing.note_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.add_contact_note(&s, &id, &body).await,
                Err(code) => Err(code),
            };
            if got.is_ok() {
                read().await;
            }
            doing.note_saving.set(false);
            match got {
                Ok(()) => {
                    doing.note_open.set(false);
                    doing.note.set(String::new());
                }
                Err(code) => doing.note_failed.set(Some(code.as_str().into())),
            }
        });
    };
    let delete_entry = move |_: ()| {
        let id = doing.of.with_untracked(|e| e.id.clone());
        doing.deleting.set(true);
        doing.delete_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_contact(&s, &id).await,
                Err(code) => Err(code),
            };
            doing.deleting.set(false);
            match got {
                // Already gone is what was wanted.
                Ok(()) | Err(ErrorCode::W404) => {
                    doing.delete_open.set(false);
                    if look.picked.with_untracked(|p| p.as_ref() == Some(&id)) {
                        look.back();
                    }
                    state.update(|b| {
                        if let BookState::Ready(b) = b {
                            b.entries.retain(|e| e.id != id);
                            for e in &mut b.entries {
                                if e.organisation.as_ref() == Some(&id) {
                                    e.organisation = None;
                                }
                            }
                        }
                    });
                    load();
                }
                Err(code) => doing.delete_failed.set(Some(code.as_str().into())),
            }
        });
    };
    // Files no contact has: sent for a form that was cancelled, or taken off one.
    let tidy = move |files: Vec<String>| {
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                // What stays behind goes with the next that is sent.
                let _ = supa.tidy_contact_files(&s, &files).await;
            }
        });
    };
    Effect::new(move |_| {
        if let Some(files) = doing.form.left_over() {
            doing.form.loose.set(Vec::new());
            tidy(files);
        }
    });
    let send = move |(sent, file): Sending| {
        let form = doing.form;
        leptos::task::spawn_local(async move {
            let on_way = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let say = |c: ErrorCode| c.as_str().to_string();
                let url = supa
                    .contact_file_link(&s, &file.name(), &file.type_(), file.size() as u64)
                    .await
                    .map_err(say)?;
                let progress = move |p| {
                    if form.has(sent) {
                        sent.update(|s| s.going = Some(p));
                    }
                };
                let id = send_percent(&url, &file, progress).await?;
                supa.finish_contact_file(&s, &id).await.map_err(say)
            };
            let got: Result<String, String> = on_way.await;
            // The form is over, or the part was taken off.
            if !form.has(sent) {
                if let Ok(id) = got {
                    tidy(vec![id]);
                }
                return;
            }
            if let Ok(id) = &got {
                form.loose.update(|l| l.push(id.clone()));
            }
            sent.update(|s| {
                s.going = None;
                match got {
                    Ok(id) => s.id = Some(id),
                    Err(code) => s.failed = Some(code),
                }
            });
        });
    };
    let open_file = move |id: String| {
        if doing.file_opening.with_untracked(Option::is_some) {
            return;
        }
        doing.file_opening.set(Some(id.clone()));
        doing.file_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.contact_file(&s, &id).await,
                Err(code) => Err(code),
            };
            doing.file_opening.set(None);
            match got {
                Ok(url) => save_original(&url),
                Err(code) => doing.file_failed.set(Some((id, code.as_str().to_string()))),
            }
        });
    };
    let acts = Acts {
        on_save: Callback::new(save_entry),
        on_share: Callback::new(share),
        on_note: Callback::new(note),
        on_delete: Callback::new(delete_entry),
        on_send: Callback::new(send),
        on_file: Callback::new(open_file),
    };

    let save = move |g: ManagedGroup| {
        groups.saving.set(true);
        groups.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_contact_group(&s, &g).await,
                Err(code) => Err(code),
            };
            groups.saving.set(false);
            match got {
                Ok(()) => {
                    load();
                    groups.back();
                }
                Err(code) => groups.failed.set(Some(code.as_str().into())),
            }
        });
    };
    // The group leaves the list at once; it is deleted when the time to undo is over.
    let delete = move |g: ManagedGroup| {
        let id = g.id.clone();
        groups.delete_failed.set(None);
        groups.deleted.update(|d| d.push(g));
        groups.back();
        let gone = id.clone();
        after_undo(
            move || {
                groups
                    .deleted
                    .with_untracked(|d| d.iter().any(|g| g.id == gone))
            },
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.delete_contact_group(&s, &id).await,
                        Err(code) => Err(code),
                    };
                    match got {
                        // Already gone is what was wanted.
                        Ok(()) | Err(ErrorCode::W404) => {
                            state.update(|b| {
                                if let BookState::Ready(b) = b {
                                    b.groups.retain(|g| g.id != id);
                                    if let Some(m) = &mut b.manage {
                                        m.groups.retain(|g| g.id != id);
                                    }
                                    for e in &mut b.entries {
                                        e.groups.retain(|g| *g != id);
                                    }
                                }
                            });
                        }
                        Err(code) => groups.delete_failed.set(Some(code.as_str().into())),
                    }
                    groups.deleted.update(|d| d.retain(|g| g.id != id));
                });
            },
        );
    };
    // The tickets about the contact open.
    let tickets = RwSignal::new(Vec::<(String, String)>::new());
    Effect::new(move |_| {
        let id = look.picked.get();
        tickets.set(Vec::new());
        let Some(id) = id else { return };
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            // Without them the contact is all there: the row only doesn't show.
            if let Ok(all) = supa.tickets_about(&s, "contact", &id).await
                && look.picked.get_untracked().as_ref() == Some(&id)
            {
                tickets.set(all);
            }
        });
    });
    let contacts_screen = move |phone: bool| {
        view! {
            <Contacts state=state look=look groups=groups phone=phone offline=offline loaded_at=loaded_at
                doing=doing acts=acts on_ticket=Some(tasks.open_one) tickets=tickets
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| phone_tool.set(None))
                on_save=Callback::new(save)
                on_delete=Callback::new(delete) />
        }
    };
    Section {
        contact_open: look.picked,
        open_contact,
        contacts_screen: Callback::new(move |phone| contacts_screen(phone).into_any()),
    }
}
