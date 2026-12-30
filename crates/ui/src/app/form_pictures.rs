//! The pictures of application and feedback forms (P1.20, P4.11): shown in the form and its preview, sent to the
//! club's Drive from the question's editor, and to its trash once no question shows them.

use leptos::prelude::*;

use super::Nav;
use crate::controls::UploadState;
use crate::screens::form_builder::FormBuilder;
use crate::screens::media::Thumbs;
use crate::screens::question_picture::{QuestionPictures, refused};
use crate::shared::drive::send_percent;

/// `feedback` is the same workshop's feedback questions: one of the two is edited at a time.
pub fn start(
    nav: Nav,
    form: FormBuilder,
    feedback: FormBuilder,
    open: RwSignal<Option<(String, String)>>,
) {
    let Nav { account, ui, .. } = nav;
    let urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let asked = StoredValue::new(std::collections::HashSet::<String>::new());
    let want = Callback::new(move |id: String| {
        if !asked
            .try_update_value(|a| a.insert(id.clone()))
            .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let still = window()
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
                .is_some_and(|m| m.matches());
            let got = match account.server() {
                Ok((supa, s)) => supa.question_picture(&s, &id, still).await.ok(),
                Err(_) => None,
            };
            let url = got
                .and_then(|b| crate::screens::public_profile::bytes_url(&b))
                .unwrap_or_default();
            urls.update(|m| {
                m.insert(id, url);
            });
        });
    });
    // One that couldn't be had is asked for again when the form opens again.
    Effect::new(move |_| {
        for f in [form, feedback] {
            f.previewing.track();
            f.editing.track();
        }
        open.track();
        let gone: Vec<String> = urls.with_untracked(|m| {
            m.iter()
                .filter(|(_, u)| u.is_empty())
                .map(|(id, _)| id.clone())
                .collect()
        });
        if !gone.is_empty() {
            asked.update_value(|a| a.retain(|id| !gone.contains(id)));
            urls.update(|m| m.retain(|_, u| !u.is_empty()));
        }
    });

    // The pictures this form had or was sent, each with its workshop.
    let known = StoredValue::new(Vec::<(String, String)>::new());
    // One came back that nobody waits for any more.
    let unwanted = RwSignal::new(0u32);
    let send = Callback::new(move |_| {
        let picture = if feedback.editing.with_untracked(Option::is_some) {
            feedback.picture
        } else {
            form.picture
        };
        let (Some(file), Some((workshop, _))) = (picture.file.get_value(), open.get_untracked())
        else {
            return;
        };
        let mine = picture.turn.get_value();
        let say = move |st: UploadState| {
            if picture.turn.get_value() == mine {
                picture.sending.update(|s| {
                    if let Some(s) = s {
                        s.1 = st;
                    }
                });
            }
        };
        say(UploadState::Uploading(0));
        leptos::task::spawn_local(async move {
            let got: Result<String, String> = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let code = |c: wameedh_core::ErrorCode| c.as_str().to_string();
                let url = supa
                    .question_picture_link(&s, &workshop, &file.type_(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let sent =
                    send_percent(&url, &file, move |p| say(UploadState::Uploading(p))).await?;
                supa.finish_question_picture(&s, &sent).await.map_err(code)
            }
            .await;
            match got {
                Ok(id) => {
                    known.update_value(|k| k.push((workshop, id.clone())));
                    if picture.turn.get_value() == mine {
                        if let Ok(u) = web_sys::Url::create_object_url_with_blob(&file) {
                            urls.update(|m| {
                                m.insert(id.clone(), u);
                            });
                        }
                        picture.file.set_value(None);
                        picture.picture.set(Some(id));
                        picture.sending.set(None);
                    } else {
                        unwanted.update(|n| *n += 1);
                    }
                }
                Err(code) => say(refused(ui.lang.get_untracked(), &code)),
            }
        });
    });
    provide_context(QuestionPictures {
        shown: Thumbs { urls, want },
        send,
    });

    // With no question open and nothing being saved, those no question shows go to the trash.
    // The server looks at the saved form, so one a failed save would lose stays.
    Effect::new(move |_| {
        unwanted.track();
        let mut at_rest = true;
        let mut shown = Vec::<String>::new();
        for f in [form, feedback] {
            let closed = f.editing.get().is_none();
            if closed {
                // What was on its way for the question that was open is no longer wanted.
                f.picture.turn.update_value(|n| *n += 1);
            }
            at_rest &= closed && !f.saving.get() && f.failed.get_untracked().is_none();
            f.questions.with(|q| {
                shown.extend(q.iter().filter_map(|q| q.settings.picture.clone()));
            });
        }
        let Some((workshop, _)) = open.get() else {
            return;
        };
        known.update_value(|k| {
            for id in &shown {
                if !k.iter().any(|(_, x)| x == id) {
                    k.push((workshop.clone(), id.clone()));
                }
            }
        });
        if !at_rest {
            return;
        }
        let unused: Vec<String> = known.with_value(|k| {
            k.iter()
                .filter(|(w, id)| *w == workshop && !shown.contains(id))
                .map(|(_, id)| id.clone())
                .collect()
        });
        if unused.is_empty() {
            return;
        }
        known.update_value(|k| k.retain(|(_, id)| !unused.contains(id)));
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                let _ = supa.tidy_question_pictures(&s, &workshop, &unused).await;
            }
        });
    });
}
