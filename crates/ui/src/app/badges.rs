//! Badges and stars for whoever gives them (P8.01), opened from People: reading them, saving
//! a badge and its mark, confirming, giving, the star rules. The marks are lent to every page
//! that shows a badge.

use super::{Nav, Route, Screen, finder};
use crate::screens::badge_form::{LIMIT, Sending, weight};
use crate::screens::badge_words::BadgeMarks;
use crate::screens::badges::{Acts, BadgesLook, BadgesPage, BadgesState, Said, Undo, confirmed};
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::media::Thumbs;
use crate::screens::public_profile::bytes_url;
use crate::screens::ticket_words::first_name;
use crate::shared::drive::send_percent;
use crate::shared::kept::kept;
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use wameedh_core::ErrorCode;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::badges::{BadgesAdmin, Due, Holder, StarRules};
use wasm_bindgen::{JsCast, JsValue};

const KEY: &str = "badges";
/// How wide and high the mark is sent.
const SIDE: u32 = 512;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    /// The reader may see them.
    pub sees: Signal<bool>,
    pub screen: Screen,
}

/// The marks, asked for once each.
fn marks(nav: Nav) -> BadgeMarks {
    let account = nav.account;
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let want = Callback::new(move |id: String| {
        if !asked
            .try_update_value(|a| a.insert(id.clone()))
            .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.badge_mark(&s, &id).await.ok(),
                Err(_) => None,
            };
            let url = got.and_then(|b| bytes_url(&b)).unwrap_or_default();
            urls.update(|m| {
                m.insert(id, url);
            });
        });
    });
    // One that couldn't be had is asked for again on the next page.
    Effect::new(move |_| {
        nav.route.track();
        nav.offline.track();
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
    BadgeMarks(Thumbs { urls, want })
}

/// The middle square of the picture chosen, as a small PNG; none when it isn't a picture.
async fn squared(url: &str) -> Option<web_sys::File> {
    let img = web_sys::HtmlImageElement::new().ok()?;
    img.set_src(url);
    wasm_bindgen_futures::JsFuture::from(img.decode())
        .await
        .ok()?;
    let side = f64::from(SIDE);
    // An SVG without a size of its own says 0: it is drawn over the whole square.
    let (w, h) = match (img.natural_width(), img.natural_height()) {
        (0, _) | (_, 0) => (side, side),
        (w, h) => (f64::from(w), f64::from(h)),
    };
    let scale = (side / w).max(side / h);
    let (dw, dh) = (w * scale, h * scale);
    let canvas: web_sys::HtmlCanvasElement =
        document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(SIDE);
    canvas.set_height(SIDE);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(
        &img,
        (side - dw) / 2.0,
        (side - dh) / 2.0,
        dw,
        dh,
    )
    .ok()?;
    let made = js_sys::Promise::new(&mut |resolve, _| {
        let done = wasm_bindgen::closure::Closure::once_into_js(move |b: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &b);
        });
        let _ = canvas.to_blob_with_type(done.unchecked_ref(), "image/png");
    });
    let blob = wasm_bindgen_futures::JsFuture::from(made).await.ok()?;
    if blob.is_null() || blob.is_undefined() {
        return None;
    }
    let say = web_sys::FilePropertyBag::new();
    say.set_type("image/png");
    web_sys::File::new_with_blob_sequence_and_options(&js_sys::Array::of1(&blob), "badge.png", &say)
        .ok()
}

fn is_mark(kind: &str) -> bool {
    matches!(kind, "image/png" | "image/jpeg" | "image/svg+xml")
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        route,
        ui,
        ..
    } = nav;
    let marks = marks(nav);
    provide_context(marks);
    let state = RwSignal::new(BadgesState::Loading);
    let look = BadgesLook::new();
    let form = look.form;
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let sees = Signal::derive(move || account.powers.with(|p| p.sees("badges")));
    let edits = move || state.with_untracked(|s| matches!(s, Load::Ready(a) if a.may));
    let load = move || {
        account.read_kept(
            state,
            KEY.into(),
            || true,
            async |supa, s| supa.badges_admin(&s).await,
        );
    };
    // Another account signs in: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            look.clear();
            state.set(Load::Loading);
        }
        who
    });
    let shown = Memo::new(move |_| {
        let on = route.get() == Route::Badges && sees.get() && user().is_some();
        (on, offline.get())
    });
    Effect::new(move |_| {
        if shown.get().0 {
            untrack(load);
        }
    });
    // Whoever doesn't wait any more isn't ticked either.
    Effect::new(move |_| {
        state.with(|s| {
            if let Load::Ready(a) = s {
                look.picked.update(|p| {
                    p.retain(|(b, who)| a.waiting.iter().any(|w| w.badge == *b && w.person == *who))
                });
            }
        });
    });
    let loaded_at = Signal::derive(move || {
        state.track();
        let me = user()?;
        kept::<BadgesAdmin>(&format!("wameedh.{KEY}.{me}")).map(|k| k.1)
    });
    // Another tab: what was said of the last one goes, and so does the form.
    Effect::new(move |was: Option<String>| {
        let tab = look.tab.get();
        if was.is_some_and(|w| w != tab) {
            look.said.set(None);
            look.failed.set(None);
            form.close();
        }
        tab
    });
    finder::answer(account, look.finder, move || look.give_open.get());

    // One thing at a time: asks, then says what was done, or its error, and reads again.
    fn ask<T: 'static>(
        nav: Nav,
        look: BadgesLook,
        load: impl Fn() + Copy + 'static,
        what: impl AsyncFnOnce(Supa, Session) -> Result<T, ErrorCode> + 'static,
        then: impl FnOnce(T) -> Option<Said> + 'static,
    ) {
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        look.said.set(None);
        leptos::task::spawn_local(async move {
            let got = match nav.account.server() {
                Ok((supa, s)) => what(supa, s).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            match got {
                Ok(v) => look.said.set(then(v)),
                Err(code) => look.failed.set(Some(code.as_str().into())),
            }
            // After an error too: a switch goes back to what is saved.
            load();
        });
    }

    let active = Callback::new(move |(id, on): (String, bool)| {
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| supa.badge_active(&s, &id, on).await,
            |()| None,
        );
    });
    let decide = Callback::new(move |(picks, give): (Vec<(String, String)>, bool)| {
        if picks.is_empty() {
            return;
        }
        let names: Vec<String> = state.with_untracked(|s| match s {
            Load::Ready(a) => a
                .waiting
                .iter()
                .filter(|w| picks.iter().any(|(b, p)| *b == w.badge && *p == w.person))
                .map(|w| w.who.clone())
                .collect(),
            _ => Vec::new(),
        });
        let n = picks.len();
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| supa.badges_decide(&s, &picks, give).await,
            move |batch| {
                look.picked.set(Vec::new());
                let lang = ui.lang.get_untracked();
                Some(Said {
                    text: if give {
                        confirmed(lang, &names)
                    } else {
                        with_n(lang, "bdg-passed", n)
                    },
                    undo: Some(Undo::Badges(batch)),
                })
            },
        );
    });
    let give = Callback::new(move |()| {
        let (Some(badge), people) = (look.giving.get_untracked(), look.to.get_untracked()) else {
            return;
        };
        if people.is_empty() {
            return;
        }
        let ids: Vec<String> = people.iter().map(|p| p.id.clone()).collect();
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| {
                let got = supa.badge_give(&s, &badge.id, &ids).await;
                look.give_open.set(false);
                got
            },
            move |batch| {
                let lang = ui.lang.get_untracked();
                Some(Said {
                    text: match people.as_slice() {
                        [one] => with(lang, "bdg-given-one", &[("a", first_name(&one.name))]),
                        l => with_n(lang, "bdg-given-n", l.len()),
                    },
                    undo: Some(Undo::Badges(batch)),
                })
            },
        );
    });
    // Who has the badge being given.
    let read_holders = move |id: String| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(l) = supa.badge_people(&s, &id).await
                && look
                    .giving
                    .with_untracked(|b| b.as_ref().is_some_and(|b| b.id == id))
            {
                look.holders.set(Some(l));
            }
        });
    };
    Effect::new(move |_| {
        if look.give_open.get()
            && let Some(b) = look.giving.get_untracked()
        {
            read_holders(b.id);
        }
    });
    let take = Callback::new(move |h: Holder| {
        let Some(b) = look.giving.get_untracked() else {
            return;
        };
        let (id, person) = (b.id.clone(), h.id.clone());
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| {
                let got = supa.badge_take(&s, &id, &person).await;
                look.give_open.set(false);
                got
            },
            move |()| {
                Some(Said {
                    text: with(
                        ui.lang.get_untracked(),
                        "bdg-taken",
                        &[("name", first_name(&h.name))],
                    ),
                    undo: None,
                })
            },
        );
    });
    let undo = Callback::new(move |u: Undo| {
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| match u {
                Undo::Badges(batch) => supa.badges_undo(&s, &batch).await,
                Undo::Star(who, step) => supa.star_undo(&s, &who, &step).await,
            },
            |()| None,
        );
    });
    let rules = Callback::new(move |r: StarRules| {
        // Shown at once; read again after, whatever happened.
        state.update(|s| {
            if let Load::Ready(a) = s {
                a.stars = r.clone();
            }
        });
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| supa.star_rules_save(&s, &r).await,
            |()| None,
        );
    });
    let star = Callback::new(move |(d, give): (Due, bool)| {
        let (person, step) = (d.person.clone(), d.step.clone());
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| {
                supa.star_decide(&s, &d.person, &d.step, give).await
            },
            move |()| {
                let key = if give {
                    "bdg-star-given"
                } else {
                    "bdg-star-passed"
                };
                Some(Said {
                    text: with(
                        ui.lang.get_untracked(),
                        key,
                        &[("name", first_name(&d.who))],
                    ),
                    undo: Some(Undo::Star(person, step)),
                })
            },
        );
    });

    // The mark: drawn small and square here, then sent to the club's Drive.
    let sent = StoredValue::new(false);
    let file = Callback::new(move |f: web_sys::File| {
        form.turn.update_value(|n| *n += 1);
        let mine = form.turn.get_value();
        let still = move || form.turn.get_value() == mine;
        let lang = ui.lang.get_untracked();
        let size = weight(lang, f.size());
        let called = f.name();
        form.file.set(with(
            lang,
            "bdg-image-size",
            &[("name", called.clone()), ("size", size)],
        ));
        form.no_image.set(false);
        form.failed.set(None);
        let bad = |code: &str| {
            form.local.set(None);
            form.picture.set(None);
            form.sending.set(Sending::Failed(code.into()));
        };
        if !is_mark(&f.type_()) {
            return bad("F-415");
        }
        if f.size() > LIMIT {
            return bad("F-413");
        }
        form.sending.set(Sending::Going(0));
        leptos::task::spawn_local(async move {
            let url = web_sys::Url::create_object_url_with_blob(&f).unwrap_or_default();
            let small = squared(&url).await;
            let _ = web_sys::Url::revoke_object_url(&url);
            let Some(small) = small else {
                if still() {
                    form.local.set(None);
                    form.picture.set(None);
                    form.sending.set(Sending::Failed("F-415".into()));
                }
                return;
            };
            if !still() {
                return;
            }
            let shown = web_sys::Url::create_object_url_with_blob(&small).ok();
            form.local.set(shown.clone());
            let got: Result<String, String> = async {
                let code = |c: ErrorCode| c.as_str().to_string();
                let (supa, s) = account.server().map_err(code)?;
                let link = supa
                    .badge_mark_link(&s, "image/png", small.size() as u64)
                    .await
                    .map_err(code)?;
                let id = send_percent(&link, &small, move |p| {
                    if still() {
                        form.sending.set(Sending::Going(p));
                    }
                })
                .await?;
                supa.finish_badge_mark(&s, &id, &called).await.map_err(code)
            }
            .await;
            // Sent, whether it is still wanted or not: what no badge shows is tidied later.
            sent.set_value(true);
            if !still() {
                return;
            }
            match got {
                Ok(id) => {
                    if let Some(u) = shown {
                        marks.0.urls.update(|m| {
                            m.insert(id.clone(), u);
                        });
                    }
                    form.picture.set(Some(id));
                    form.file.set(called);
                    form.sending.set(Sending::No);
                }
                Err(code) => {
                    form.picture.set(None);
                    form.sending.set(Sending::Failed(code));
                }
            }
        });
    });
    // The form closes: marks no badge shows go to the trash, once Undo's time is past.
    Effect::new(move |was: Option<bool>| {
        let open = form.open.get();
        if was == Some(true) && !open && sent.get_value() {
            sent.set_value(false);
            after_undo(
                move || !form.open.get_untracked() && !form.saving.get_untracked(),
                move || {
                    leptos::task::spawn_local(async move {
                        if let Ok((supa, s)) = account.server() {
                            let _ = supa.tidy_badge_marks(&s).await;
                        }
                    });
                },
            );
        }
        open
    });

    let save = Callback::new(move |()| {
        if form.saving.get_untracked() || !edits() {
            return;
        }
        let Some(b) = form.written(ui.lang.get_untracked()) else {
            return;
        };
        form.saving.set(true);
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.badge_save(&s, &b).await,
                Err(code) => Err(code),
            };
            form.saving.set(false);
            match got {
                Ok(_) => {
                    form.close();
                    look.failed.set(None);
                    look.said.set(Some(Said {
                        text: crate::i18n::t(ui.lang.get_untracked(), "bdg-saved", None),
                        undo: None,
                    }));
                    load();
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let delete = Callback::new(move |()| {
        let Some(b) = form.was.get_untracked() else {
            return;
        };
        ask(
            nav,
            look,
            load,
            async move |supa: Supa, s: Session| {
                let got = supa.badge_delete(&s, &b.id).await;
                look.deleting.set(false);
                form.close();
                got
            },
            |()| None,
        );
    });
    let acts = Acts {
        active,
        file,
        save,
        delete,
        decide,
        give,
        take,
        undo,
        rules,
        star,
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load();
        }),
        back: Callback::new(move |()| route.set(Route::Tabs)),
    };
    let screen = move |phone: bool| {
        view! {
            <BadgesPage state=state look=look acts=acts offline=offline loaded_at=loaded_at
                this_year=js_sys::Date::new_0().get_full_year() as i32 phone=phone />
        }
    };
    Section {
        open: Callback::new(move |()| {
            look.clear();
            route.set(Route::Badges);
        }),
        sees,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}

#[cfg(test)]
mod tests {
    use super::is_mark;

    #[test]
    fn only_these_pictures_are_marks() {
        assert!(is_mark("image/svg+xml") && is_mark("image/png") && is_mark("image/jpeg"));
        assert!(!is_mark("image/gif") && !is_mark("application/pdf") && !is_mark(""));
    }
}
