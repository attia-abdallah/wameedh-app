//! P2.06 Scanner (79:770, PC 147:17841): the camera looks for a member QR; under it, what the
//! last scan came to. With groups, it first asks which one they scan for (abdallah, 16 Dec).
//! The camera's moving picture is the only thing that moves here.

use leptos::prelude::*;
use wameedh_supa::door::{Door, Entry, State};
use wasm_bindgen::JsCast;
use web_sys::{HtmlCanvasElement, MediaStream};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::door::{Acts, Head, Look, Notes, View, group_words, head, result, seats};
use crate::shared::camera::{Camera, read_qr, stop, stream};
use crate::shared::load::Load;

/// How often it looks for a QR.
const LOOK_EVERY: std::time::Duration = std::time::Duration::from_millis(150);
/// The same QR still held there isn't another scan; gone this long, it is.
const GONE_FOR: f64 = 2000.0;

#[component]
pub fn Scanner(
    look: Look,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
    /// Debug pages: what the camera says, without one.
    #[prop(optional_no_strip)]
    start: Option<Camera>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let video = NodeRef::<leptos::html::Video>::new();
    let camera = RwSignal::new(start.unwrap_or(Camera::Opening));
    let typing = RwSignal::new(false);
    let typed = RwSignal::new(String::new());
    let going = StoredValue::new_local(None::<MediaStream>);
    let canvas = StoredValue::new_local(None::<HtmlCanvasElement>);
    let last = StoredValue::new((String::new(), 0.0_f64));
    // Counts the openings: a camera that comes after the page was left is let go.
    let turn = StoredValue::new(0u32);
    let end = move || {
        let _ = turn.try_update_value(|n| *n += 1);
        if let Some(s) = going.try_update_value(Option::take).flatten() {
            stop(&s);
        }
    };
    let begin = move || {
        if start.is_some() {
            return;
        }
        end();
        let mine = turn.get_value();
        camera.set(Camera::Opening);
        leptos::task::spawn_local(async move {
            let got = stream(1280, 720).await;
            if turn.try_get_value() != Some(mine) {
                if let Ok(s) = got {
                    stop(&s);
                }
                return;
            }
            match got {
                Ok(s) => {
                    if let Some(v) = video.get_untracked() {
                        v.set_src_object(Some(&s));
                        let _ = v.play();
                    }
                    going.set_value(Some(s));
                    camera.set(Camera::On);
                }
                Err(why) => camera.set(why),
            }
        });
    };
    let ready = Memo::new(move |_| {
        look.state
            .with(|s| matches!(s, Load::Ready(d) if !d.sessions.is_empty()))
    });
    let asks_group = Memo::new(move |_| {
        look.grp.with(Option::is_none)
            && look
                .state
                .with(|s| matches!(s, Load::Ready(d) if d.groups.len() > 1))
    });
    // The camera opens once there is something to check people in to.
    let wanted = Memo::new(move |_| ready.get() && !asks_group.get());
    Effect::new(move |_| {
        if video.get().is_some() && wanted.get() {
            begin();
        } else {
            end();
        }
    });
    let looking = set_interval_with_handle(
        move || {
            if camera.get_untracked() != Camera::On || typing.get_untracked() || start.is_some() {
                return;
            }
            if canvas.with_value(Option::is_none) {
                let made = document()
                    .create_element("canvas")
                    .ok()
                    .and_then(|c| c.dyn_into().ok());
                canvas.set_value(made);
            }
            let (Some(v), Some(c)) = (video.get_untracked(), canvas.get_value()) else {
                return;
            };
            let Some(says) = read_qr(&v, &c) else { return };
            let now = js_sys::Date::now();
            let (was, at) = last.get_value();
            last.set_value((says.clone(), now));
            if was != says || now - at > GONE_FOR {
                acts.on_code.run(says);
            }
        },
        LOOK_EVERY,
    );
    on_cleanup(move || {
        end();
        if let Ok(l) = looking {
            l.clear();
        }
    });

    let session = move || look.session.get().unwrap_or_default();
    let counted = move || look.door().map(|d| head(ui.lang.get(), &d, &session()));
    let chosen = move || look.grp.get().flatten();
    // "Group B, Lab B12. 19 of 30", to change with a press.
    let scanning_for = move || {
        let d = look.door().filter(|d| d.groups.len() > 1)?;
        look.grp.get()?;
        let lang = ui.lang.get();
        let words = match chosen() {
            Some(g) => format!(
                "{}. {}",
                group_words(lang, &d, &g, &session())?,
                seats(lang, &d, &g)
            ),
            None => t(lang, "dr-any-group", None),
        };
        let label = format!("{words}. {}", t(lang, "dr-change-group", None));
        Some(view! {
            <button type="button" class="sc-for t-label" aria-label=label
                on:click=move |_| look.grp.set(None)>
                <span>{words}</span><IconView icon=Icon::ChevronDown size=16 />
            </button>
        })
    };
    let again = move |change: fn(&mut Entry)| {
        Callback::new(move |()| {
            if let Some(mut e) = look.seen.get_untracked().map(|s| s.entry) {
                change(&mut e);
                acts.on_entry.run(e);
            }
        })
    };
    let under = move || {
        let lang = ui.lang.get();
        let w = |k: &str| t(lang, k, None);
        let seen = look.seen.get();
        let door = look.door();
        let (icon, title, line) = match (seen.as_ref().zip(door.as_ref()), camera.get()) {
            (Some((s, d)), _) => {
                let (i, a, b) = result(
                    lang,
                    d,
                    s,
                    look.waits(),
                    look.loaded_at.get().as_deref(),
                    phone,
                );
                (Some(i), a, b)
            }
            (None, Camera::Opening) => (
                None,
                w("of-camera-opening"),
                Some(w(if phone { "dr-or-type" } else { "dr-or-hand" })),
            ),
            (None, Camera::On) => (
                None,
                w(if phone { "dr-point" } else { "dr-hold" }),
                Some(w(if phone { "dr-or-type" } else { "dr-or-hand" })),
            ),
            (None, Camera::Blocked) => (
                None,
                w("of-camera-blocked"),
                Some(w(if phone {
                    "dr-blocked-phone"
                } else {
                    "dr-blocked-pc"
                })),
            ),
            (None, Camera::Missing) => (
                None,
                w("of-camera-none"),
                Some(w(if phone {
                    "dr-missing-phone"
                } else {
                    "dr-missing-pc"
                })),
            ),
        };
        let more = seen.as_ref().and_then(|s| match (s.answer.state, s.not_listed) {
            (_, true) | (State::NotAccepted, _) => Some(view! {
                <div class="sc-more">
                    <Button label=w("dr-anyway") kind=ButtonKind::Secondary on_click=again(|e| e.anyway = true) />
                </div>
            }
            .into_any()),
            (State::OtherGroup, _) => {
                let d = door.clone().unwrap_or_default();
                let name = chosen()
                    .and_then(|g| d.groups.iter().find(|x| x.id == g).map(|g| g.name.clone()))
                    .unwrap_or_default();
                let mut a = fluent_bundle::FluentArgs::new();
                a.set("name", name);
                Some(view! {
                    <div class="sc-more">
                        <Button label=w("dr-here-today") kind=ButtonKind::Secondary on_click=again(|e| e.here = true) />
                        <Button label=t(lang, "dr-move", Some(&a)) kind=ButtonKind::Quiet on_click=again(|e| e.moves = true) />
                    </div>
                }
                .into_any())
            }
            _ => None,
        });
        let failed = matches!(camera.get(), Camera::Blocked | Camera::Missing).then(|| view! {
            <Button label=w("me-retry") kind=ButtonKind::Secondary on_click=Callback::new(move |()| begin()) />
        });
        view! {
            <div class="sc-result" role="status">
                <h2 class="sc-line t-title">
                    {icon.map(|i| view! { <IconView icon=i size=24 /> })}
                    <span dir="auto">{title}</span>
                </h2>
                {line.map(|l| view! { <p class="t-body">{l}</p> })}
                {more}
            </div>
            <div class="sc-tools">
                {failed}
                {if phone {
                    view! { <Button label=w("dr-type") kind=ButtonKind::Quiet on_click=Callback::new(move |()| typing.set(true)) /> }.into_any()
                } else {
                    view! { <Button label=w("dr-by-hand") kind=ButtonKind::Quiet on_click=Callback::new(move |()| acts.on_view.run(View::Hand)) /> }.into_any()
                }}
                {phone.then(|| view! {
                    <Button label=w("dr-list") kind=ButtonKind::Quiet on_click=Callback::new(move |()| acts.on_view.run(View::Hand)) />
                })}
            </div>
        }
    };
    let groups = move |d: Door| {
        let lang = ui.lang.get();
        let s = session();
        view! {
            <div class="sc-groups">
                <h2 class="t-title">{t(lang, "dr-which-group", None)}</h2>
                <ListCard>
                    {d.groups.iter().map(|g| {
                        let id = g.id.clone();
                        view! {
                            <ListRow title=group_words(lang, &d, &g.id, &s).unwrap_or_default() caption=seats(lang, &d, &g.id)
                                end=RowEnd::Chevron on_click=Callback::new(move |()| look.grp.set(Some(Some(id.clone())))) />
                        }
                    }).collect_view()}
                    <ListRow title=t(lang, "dr-any-group", None) caption=t(lang, "dr-any-group-body", None)
                        end=RowEnd::Chevron on_click=Callback::new(move |()| look.grp.set(Some(None))) />
                </ListCard>
            </div>
        }
    };
    let on_typed = move || {
        let n = typed.get_untracked();
        if !n.trim().is_empty() {
            typing.set(false);
            typed.set(String::new());
            acts.on_number.run(n);
        }
    };
    let top = move || {
        if phone {
            view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                </nav>
            }
            .into_any()
        } else {
            view! { <Head title=tr("dr-scan-title") on_back=acts.on_back phone=false /> }.into_any()
        }
    };
    view! {
        <div class="wm mw sc" class:wm-phone=phone class:sc-phone=phone>
            {top()}
            {move || match look.state.get() {
                Load::Loading => Some(view! { <p class="sc-wait t-body">{tr("dr-loading")}</p> }.into_any()),
                Load::Error(code) => Some(crate::screens::contacts::not_loaded(ui.lang.get(), "dr-error", code, acts.on_retry)),
                Load::Ready(d) if d.sessions.is_empty() => Some(view! {
                    <StateBlock icon=Icon::Calendar title=tr("dr-no-session") body=tr("dr-no-session-body") />
                }.into_any()),
                Load::Ready(d) => asks_group.get().then(|| groups(d).into_any()),
            }}
            <div class="sc-body" hidden=move || !wanted.get() || look.session.with(Option::is_none)>
                <Notes look=look acts=acts offline=offline />
                <div class="sc-camera" data-theme="night">
                    <video node_ref=video autoplay playsinline prop:muted=true></video>
                    <p class="t-label">{counted}</p>
                    {scanning_for}
                    <span class="sc-aim" aria-hidden="true"><i></i><i></i><i></i><i></i></span>
                </div>
                {under}
            </div>
            <Sheet open=typing title=tr("dr-type") form=true
                actions=Box::new(move || view! {
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| typing.set(false)) />
                    <Button label=tr("dr-check-in") disabled=Signal::derive(move || typed.with(|t| t.trim().is_empty()))
                        on_click=Callback::new(move |()| on_typed()) />
                }.into_any())>
                <form on:submit=move |ev| { ev.prevent_default(); on_typed(); }>
                    <TextField label=tr("dr-number") value=typed helper=tr("dr-number-help") autocomplete="off" />
                </form>
            </Sheet>
        </div>
    }
}

/// `#scan-*`.
#[cfg(debug_assertions)]
#[component]
pub fn ScannerPreview(state: String) -> impl IntoView {
    use crate::screens::door::{Seen, sample};
    use wameedh_supa::door::Answer;
    let ui = expect_context::<Ui>();
    let look = Look::new();
    let ar = move || ui.lang.get_untracked() == wameedh_core::Lang::Ar;
    let mut door = sample::door(ui.lang.get_untracked());
    // Figma: 14 of 24 in.
    let mut left = 14;
    door.attendance.retain(|m| {
        let keep = m.status == "present" && left > 0;
        left -= i32::from(keep);
        keep
    });
    look.session.set(Some("s1".into()));
    look.grp.set(match state.as_str() {
        "groups" => None,
        "other" | "for" => Some(Some("b".into())),
        _ => Some(None),
    });
    if !matches!(state.as_str(), "groups" | "other" | "for") {
        door.groups.truncate(1);
    }
    let who = |st: State, i: usize, at: &str| Answer {
        state: st,
        name: Some(door.people[i].name.clone()),
        person: Some(door.people[i].id.clone()),
        at: Some(at.into()),
        grp: Some("a".into()),
        waiting: None,
    };
    let sara = Answer {
        state: State::NotAccepted,
        name: Some(
            if ar() {
                "سارة مزيان"
            } else {
                "Sara Meziane"
            }
            .into(),
        ),
        waiting: Some(3),
        ..Answer::default()
    };
    let answer = match state.as_str() {
        "in" => Some(who(State::In, 0, "13:56")),
        "already" => Some(who(State::Already, 4, "13:41")),
        "not" => Some(sara),
        "unknown" | "notlisted" => Some(Answer::default()),
        "offline" => Some(who(State::In, 3, "13:56")),
        "other" => Some(who(State::OtherGroup, 0, "13:56")),
        _ => None,
    };
    look.seen.set(answer.map(|answer| Seen {
        answer,
        waits: state == "offline",
        not_listed: state == "notlisted",
        ..Seen::default()
    }));
    if matches!(state.as_str(), "offline" | "notsent") {
        use crate::screens::door::{Waiting, What};
        look.waiting.set(vec![
            Waiting {
                workshop: "embedded".into(),
                session: "s1".into(),
                what: What::In(Entry::default()),
            };
            3
        ]);
        look.failed
            .set((state == "notsent").then(|| "A-403".into()));
    }
    look.loaded_at
        .set((state == "notlisted").then(|| "09:40".into()));
    look.state.set(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "nosession" => Load::Ready(Door::default()),
        _ => Load::Ready(door),
    });
    let camera = match state.as_str() {
        "starting" => Camera::Opening,
        "blocked" => Camera::Blocked,
        "missing" => Camera::Missing,
        _ => Camera::On,
    };
    let offline = Signal::stored(matches!(state.as_str(), "offline" | "notlisted"));
    sample::framed("workshop-management", move |phone| {
        view! { <Scanner look=look acts=sample::acts() offline=offline phone=phone start=Some(camera) /> }.into_any()
    })
}
