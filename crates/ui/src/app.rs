//! The app root: language, direction and theme on `<html>`, then the screens.
//! Screens are built one by one from the Figma frames (docs/build-ledger.md). After
//! the launch flash and first opening, the root shows the phone shell (P0.04), or the
//! PC shell (P0.05) from 840 wide.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::prefs::{self, Theme};
use crate::screens::delete_account::{DeleteAccount, DeleteState};
use crate::screens::first_opening::FirstOpening;
use crate::screens::launch::Launch;
use crate::screens::not_found::NotFound;
use crate::screens::shell::{PcShell, PhoneShell, TabId, Who, is_web, use_pc, use_sidebar};
use crate::screens::standing::{Standing, StandingScreen};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Launch,
    FirstOpening,
    /// P0.03, opened from the terms link of P0.02.
    Terms,
    App,
}

/// What every screen can read: the language and the theme in use.
#[derive(Clone, Copy)]
pub struct Ui {
    pub lang: RwSignal<Lang>,
    pub theme: RwSignal<Theme>,
}

#[component]
pub fn App() -> impl IntoView {
    let ui = Ui {
        lang: RwSignal::new(prefs::stored_lang().unwrap_or_else(prefs::device_lang)),
        theme: RwSignal::new(prefs::stored_theme()),
    };
    provide_context(ui);
    provide_context(crate::fonts::ClubNameFont(RwSignal::new(None)));
    crate::fonts::load();
    let account = crate::session::provide_account();

    // Debug pages: "-open" in the address opens the first filter or Select, to compare
    // the choice menu with P0.30 "filter open" (the routes ignore the word).
    #[cfg(debug_assertions)]
    if window()
        .location()
        .hash()
        .is_ok_and(|h| h.contains("-open"))
    {
        set_timeout(
            || {
                if let Some(el) = document()
                    .query_selector(".people-filter, .field-select")
                    .ok()
                    .flatten()
                    .and_then(|e| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(e).ok())
                {
                    el.click();
                }
            },
            std::time::Duration::from_millis(400),
        );
    }

    // Keep <html lang dir data-theme> in step with the choices (design-rules 17:
    // dir and lang on the root, never a mirror transform).
    Effect::new(move |_| {
        let lang = ui.lang.get();
        let theme = ui.theme.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", lang.tag());
            let _ = root.set_attribute("dir", lang.dir().as_attr());
            let _ = root.set_attribute("data-theme", theme.attr());
        }
    });

    // address: #gallery | Controls | Every shared control from the Figma Components page, side by side | lang day
    #[cfg(debug_assertions)]
    if window()
        .location()
        .hash()
        .is_ok_and(|h| h.starts_with("#gallery"))
    {
        return view! { <main id="app"><crate::gallery::Gallery /></main> }.into_any();
    }
    // address: #first | P0.02 First opening | Language, the terms tick and Continue, as on the very first start | lang day phone
    // `#first` (debug builds) opens P0.02 straight away; `#first-ar-day` and the like
    // pick the language and theme, and `-phone` the 393 wide frame.
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#first").map(str::to_string))
    {
        for part in rest.split('-').skip(1) {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><FirstOpening on_done=Callback::new(|_| ()) on_terms=Callback::new(|_| ()) /></main> }.into_any();
    }
    // address: #shell-{full,visitor,account,scrolled,loading,offline} | P0.04 Phone shell | The frame every tab sits in, with Figma's sample rows | lang day phone
    // `#shell-offline-ar-day-phone` (debug builds) opens a P0.04 state with Figma's samples.
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#shell-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let room = state == "scrolled";
        return view! {
            <main id="app" class:shell-scroll-room=room><crate::gallery::ShellPreview state=state /></main>
        }
        .into_any();
    }
    // address: #palette-{full,recent,none,searching,offline} | P0.06 Command palette | Ctrl K over the PC shell, with Figma's sample results | lang day
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#palette-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::gallery::PalettePreview state=state /></main> }
            .into_any();
    }
    // address: #pcshell-{full,empty,collapsed,hover,loading,offline} | P0.05 PC shell | The sidebar and a list with its inspector, with Figma's sample rows; hover is the folded sidebar hovered (bulb turned toggle) | lang day
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#pcshell-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::gallery::PcShellPreview state=state /></main> }
            .into_any();
    }
    // address: #iphone-{full,loading} | P0.07 Web shell | The web on iPhone in Safari: Me with the Add to Home Screen card, the tab bar above Safari's bar | lang day
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#iphone-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        if let Some(b) = document().body() {
            let _ = b.set_attribute("data-frame", "iphone");
        }
        return view! { <main id="app"><crate::gallery::IphonePreview state=state /></main> }
            .into_any();
    }
    // address: #web-{full,loading,offline} | P0.07 Web shell | Nothing picked yet: the list alone in a wide browser (the same state opens the desktop app) | lang day
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#web-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::gallery::PcShellPreview state=format!("alone-{state}") /></main> }
            .into_any();
    }
    // address: #signup-{full,empty,taken,short,long,sending,offline,live} | P0.11 Create an account | Figma's sample answers; `live` sends to the Supabase project baked into the build and logs the answer | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#signup-").map(str::to_string))
    {
        use crate::screens::create_account::{CreateAccount, SignupOutcome, SignupState, attempt};
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let sample = !matches!(state.as_str(), "empty" | "live");
        let arabic = ui.lang.get_untracked() == Lang::Ar;
        let name = RwSignal::new(if !sample {
            String::new()
        } else if arabic {
            "أمينة بلقاسم".into()
        } else {
            "Amina Belkacem".into()
        });
        let email = RwSignal::new(match state.as_str() {
            "long" => "amina.belkacem.electronique.l3.groupe2@univ-boumerdes.dz".to_string(),
            _ if sample => "example@gmail.com".to_string(),
            _ => String::new(),
        });
        let password = RwSignal::new(match state.as_str() {
            "short" => "0123".to_string(),
            _ if sample => "012345678901".to_string(),
            _ => String::new(),
        });
        let signup = RwSignal::new(match state.as_str() {
            "taken" => SignupState::Taken,
            "short" => SignupState::Short,
            "sending" => SignupState::Busy,
            "notsent" => SignupState::Failed(wameedh_core::ErrorCode::N500),
            _ => SignupState::Idle,
        });
        let live = state == "live";
        let submit = Callback::new(move |(n, e, p): (String, String, String)| {
            signup.set(SignupState::Busy);
            if live {
                leptos::task::spawn_local(async move {
                    let outcome = attempt(n, e, p, ui.lang.get_untracked()).await;
                    web_sys::console::log_1(&format!("{outcome:?}").into());
                    signup.set(match outcome {
                        SignupOutcome::Stay(s) => s,
                        _ => SignupState::Idle,
                    });
                });
            }
        });
        let offline: Signal<bool> = if live {
            crate::screens::log_in::offline_signal()
        } else {
            Signal::stored(state == "offline")
        };
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><CreateAccount name=name email=email password=password state=signup offline=offline
                on_submit=submit on_back=nothing on_log_in=nothing /></main>
        }
        .into_any();
    }
    // address: #profile-{full,partly,taken,phonetaken,phoneformat,apply,end,saving,notsaved,offline,photo,uploading,big,type,failed,notigee,live}[-ar|-fr][-day][-phone] | P0.13 Complete your profile | Figma's sample answers for each state; `end` opens scrolled to the end; `live` reads and saves the signed-in account | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#profile-").map(str::to_string))
    {
        use crate::screens::complete_profile::{
            self as profile, CompleteProfile, Field, Photo, Purpose, SaveState,
        };
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let photo = RwSignal::new(match state.as_str() {
            "photo" => Photo::Picked(profile::SAMPLE_PHOTO.to_string()),
            "uploading" => Photo::Uploading,
            "big" => Photo::TooBig("me.heic".into(), 14),
            "type" => Photo::WrongType("me.gif".into()),
            "failed" => Photo::Failed("me.jpg".into(), "F-500".into()),
            _ => Photo::None,
        });
        let saving = RwSignal::new(match state.as_str() {
            "saving" => SaveState::Busy,
            "notsaved" => SaveState::NotSaved,
            _ => SaveState::Idle,
        });
        let purpose = if state == "apply" {
            Purpose::Apply("Embedded Systems".into())
        } else {
            Purpose::Profile
        };
        let live = state == "live";
        let offline: Signal<bool> = if live {
            crate::screens::log_in::offline_signal()
        } else {
            Signal::stored(state == "offline")
        };
        let fields = RwSignal::new(None::<Vec<Field>>);
        if live {
            leptos::task::spawn_local(async move {
                let session = account.session.get_untracked();
                if let (Some(supa), Some(s)) = (crate::session::supa(), session) {
                    fields.set(profile::load(&supa, &s, photo).await);
                }
            });
        } else {
            let knew = matches!(state.as_str(), "partly" | "taken" | "apply");
            let sample = |key: &str| -> &'static str {
                match key {
                    "username" if state == "taken" => "amina",
                    "username" => "amina.bk",
                    "phone" if state == "phoneformat" => "0550 41 27",
                    "phone" => "0550 41 27 93",
                    "student_id" if state == "taken" => "2324",
                    "igee_student" if state == "notigee" => "false",
                    "igee_student" => "true",
                    "level" => "L3",
                    "group" => "G3",
                    "knew_wameedh" if knew => profile::SAMPLE_KNEW,
                    _ => "",
                }
            };
            let list: Vec<Field> = profile::sample_questions()
                .into_iter()
                .map(|q| {
                    let v = sample(&q.key);
                    Field::new(q, v, false)
                })
                .collect();
            if state == "taken" {
                let lang = ui.lang.get_untracked();
                let sent = serde_json::json!({ "username": "amina" });
                let _ = profile::collect(lang, &list);
                profile::apply_saved(
                    lang,
                    &list,
                    &sent,
                    &wameedh_supa::profile::Saved::Taken {
                        key: "username".into(),
                        suggestions: vec!["amina.bk".into(), "amina2324".into()],
                    },
                );
            }
            let phone_error = match state.as_str() {
                "phonetaken" => Some(wameedh_supa::profile::Saved::Taken {
                    key: "phone".into(),
                    suggestions: vec![],
                }),
                "phoneformat" => Some(wameedh_supa::profile::Saved::Invalid {
                    key: "phone".into(),
                }),
                _ => None,
            };
            if let Some(saved) = phone_error {
                let lang = ui.lang.get_untracked();
                profile::apply_saved(lang, &list, &serde_json::json!({}), &saved);
            }
            fields.set(Some(list));
        }
        let save = Callback::new(move |_| {
            let Some(list) = fields.get_untracked() else {
                return;
            };
            let lang = ui.lang.get_untracked();
            let answers = profile::collect(lang, &list);
            saving.set(SaveState::Busy);
            if live {
                leptos::task::spawn_local(async move {
                    let session = account.session.get_untracked();
                    let result = match (crate::session::supa(), session) {
                        (Some(supa), Some(s)) => supa.save_profile(&s, &answers).await.ok(),
                        _ => None,
                    };
                    web_sys::console::log_1(&format!("{result:?}").into());
                    match result {
                        Some(saved) => {
                            saving.set(SaveState::Idle);
                            profile::apply_saved(lang, &list, &answers, &saved);
                        }
                        None => saving.set(SaveState::NotSaved),
                    }
                });
            }
        });
        if state == "end" {
            request_animation_frame(|| {
                if let Some(b) = document().query_selector(".profile-body").ok().flatten() {
                    b.set_scroll_top(100_000);
                }
            });
        }
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app">{move || fields.get().map(|list| view! {
                <CompleteProfile fields=list photo=photo state=saving purpose=purpose.clone()
                    offline=offline on_save=save on_later=nothing />
            })}</main>
        }
        .into_any();
    }
    // address: #edit-{full,saving,saved,error,offline,long,contact,instagram,linkedin,github,refused}[-ar|-fr][-day][-phone] | P0.19 Edit profile | Figma's sample profile in each state; contact, instagram, linkedin, github and refused open scrolled to Contact | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#edit-").map(str::to_string))
    {
        use crate::screens::complete_profile::{self as profile, Field, Photo};
        use crate::screens::edit_profile::{
            ContactField, EditForm, EditProfile, EditState, Linked,
        };
        use crate::screens::shell::{PcShell, use_pc, use_sidebar};
        use wameedh_supa::profile::Contact;
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let arabic = ui.lang.get_untracked() == Lang::Ar;
        let knew = match ui.lang.get_untracked() {
            Lang::Ar => "رأيت روبوت Roboko 2026 في يوم الأبواب المفتوحة.",
            Lang::Fr => "J’ai vu le robot de Roboko 2026 aux portes ouvertes.",
            _ => "Saw the Roboko 2026 robot at the open day.",
        };
        // Figma draws one locked answer after Contact; the app shows every question.
        let fields: Vec<Field> = profile::sample_questions()
            .into_iter()
            .filter(|q| matches!(q.key.as_str(), "username" | "phone" | "knew_wameedh"))
            .map(|q| {
                let (value, locked) = match q.key.as_str() {
                    "username" => ("amina.bk", false),
                    "phone" => ("0550 41 27 93", false),
                    _ => (knew, true),
                };
                Field::new(q, value, locked)
            })
            .collect();
        let linked_github = matches!(state.as_str(), "github");
        let mut rows = vec![
            Contact {
                kind: "phone".into(),
                value: None,
                public: false,
            },
            Contact {
                kind: "email".into(),
                value: None,
                public: false,
            },
            Contact {
                kind: "linkedin".into(),
                value: Some("linkedin.com/in/amina-belkacem".into()),
                public: true,
            },
            Contact {
                kind: "telegram".into(),
                value: Some("amina_bk".into()),
                public: false,
            },
        ];
        if linked_github {
            rows.push(Contact {
                kind: "github".into(),
                value: Some("aminabk".into()),
                public: true,
            });
        }
        let name = match (state.as_str(), arabic) {
            ("long", _) => "Mohamed El Amine Abderrahmane Benabdelmoumene",
            (_, true) => "أمينة بلقاسم",
            _ => "Amina Belkacem",
        };
        let form = EditForm::new(name, "amina.bk@gmail.com", fields, ContactField::all(&rows));
        form.email.set("example@gmail.com".into());
        form.mark_saved();
        let photo = RwSignal::new(Photo::Picked(profile::SAMPLE_PHOTO.to_string()));
        let edit_state = RwSignal::new(match state.as_str() {
            "saving" => EditState::Busy,
            "saved" => EditState::Saved,
            "error" => EditState::NotSaved,
            _ => EditState::Idle,
        });
        let linked = RwSignal::new(match state.as_str() {
            "github" => Linked::Github(Some(if arabic {
                "البيت البلاستيكي الذكي".into()
            } else {
                "Smart greenhouse".into()
            })),
            "refused" => Linked::Refused("G-502".into()),
            _ => Linked::None,
        });
        let offline = Signal::stored(state == "offline");
        let sheet = match state.as_str() {
            "instagram" => Some(("instagram", "@amina.makes")),
            "linkedin" => Some(("linkedin", "amina belkacem")),
            _ => None,
        };
        // On PC the window scrolls (the shell is as tall as its page); Figma's PC sheet
        // frames show the top of the page.
        let phone_frame = document()
            .body()
            .is_some_and(|b| b.get_attribute("data-frame").as_deref() == Some("phone"));
        if matches!(state.as_str(), "contact" | "github" | "refused")
            || (phone_frame && sheet.is_some())
        {
            set_timeout(
                || {
                    if let Some(el) = document().query_selector(".contact").ok().flatten() {
                        el.scroll_into_view();
                    }
                },
                std::time::Duration::from_millis(100),
            );
        }
        let pc = use_pc();
        let sidebar = use_sidebar();
        let section = RwSignal::new("me");
        let nothing = Callback::new(|_| ());
        let form = StoredValue::new(form);
        let screen = move || {
            let form = form.get_value();
            view! {
                <EditProfile form=form photo=photo state=edit_state linked=linked offline=offline
                    on_save=Callback::new(move |_| edit_state.set(EditState::Saved)) on_back=nothing
                    on_link_github=nothing sample_sheet=sheet.unwrap_or(("", "")) />
            }
        };
        return view! {
            <main id="app">
                <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen}</div> }>
                    <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
                </Show>
            </main>
        }
        .into_any();
    }
    // address: #standing-{suspended,ended,closed,bare,open}[-ar|-fr][-day][-phone] | P0.22 Session ended or suspended | Figma's samples; bare is a closed account known only as closed, open is a suspension with no end | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#standing-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("suspended").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let lang = ui.lang.get_untracked();
        let (name, title, message) = match lang {
            Lang::Ar => (
                "ياسين والي",
                "الرئيس",
                "غبت عن ثلاث ورشات متتالية بعد قبولك. يمكنك الترشح مجددًا في جانفي.",
            ),
            Lang::Fr => (
                "Yacine Ouali",
                "président",
                "Tu as manqué trois ateliers de suite après avoir été accepté. Tu pourras candidater à nouveau en janvier.",
            ),
            Lang::En => (
                "Yacine Ouali",
                "president",
                "You missed three workshops in a row after being accepted. You can apply again in January.",
            ),
        };
        let standing = match state.as_str() {
            "ended" => Standing::SessionEnded,
            "closed" => Standing::Closed {
                who: Some("@rayan2005".into()),
                closed_on: Some("2026-12-09".into()),
                other: true,
            },
            "bare" => Standing::Closed {
                who: None,
                closed_on: None,
                other: false,
            },
            _ => Standing::Suspended(wameedh_supa::profile::Suspension {
                id: String::new(),
                since: "2026-12-03".into(),
                until: (state != "open").then(|| "2027-01-03".into()),
                message: message.into(),
                from_name: name.into(),
                from_title: Some(title.into()),
            }),
        };
        let pc = use_pc();
        return view! {
            <main id="app"><StandingScreen standing=standing pc=pc on_done=Callback::new(|_| ()) /></main>
        }
        .into_any();
    }
    // address: #delete-{full,typed,sending,notsent,code,wrong,expired,many,deleting,error,deleted,email}[-ar|-fr][-day][-phone] | P0.21 Delete account | Figma's sample (username amina.bk); typed has it typed, code and after have the code entered, email is an account without a username | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#delete-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let pc = use_pc();
        let sidebar = use_sidebar();
        let section = RwSignal::new("settings");
        let nothing = Callback::new(|_| ());
        let delete_state = RwSignal::new(match state.as_str() {
            "sending" => DeleteState::Sending,
            "notsent" => DeleteState::NotSent(wameedh_core::ErrorCode::N500),
            "code" => DeleteState::Code,
            "wrong" => DeleteState::Wrong,
            "expired" => DeleteState::Expired,
            "many" => DeleteState::TooMany,
            "deleting" => DeleteState::Deleting,
            "error" => DeleteState::Error(wameedh_core::ErrorCode::D500),
            "deleted" => DeleteState::Deleted(true),
            _ => DeleteState::Full,
        });
        let email = state == "email";
        let typed = RwSignal::new(
            if matches!(state.as_str(), "typed" | "sending" | "notsent")
                || delete_state.get_untracked().on_code_step()
            {
                "amina.bk".to_string()
            } else {
                String::new()
            },
        );
        let code = RwSignal::new(if delete_state.get_untracked().on_code_step() {
            "482193".to_string()
        } else {
            String::new()
        });
        let expected = Signal::stored(if email {
            "amina.bk@gmail.com".to_string()
        } else {
            "amina.bk".to_string()
        });
        let screen = move || {
            view! {
                <DeleteAccount state=delete_state sent_to=Signal::stored("am…k@gmail.com".to_string()) expected=expected
                    has_username=Signal::stored(!email) typed=typed code=code on_back=nothing
                    on_send=Callback::new(move |_| ()) on_delete=Callback::new(move |_| ()) on_close=nothing />
            }
        };
        return view! {
            <main id="app">
                <Show when=move || pc.get() fallback=move || view! { <div class="delete-phone">{screen}</div> }>
                    <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
                </Show>
            </main>
        }
        .into_any();
    }
    // address: #settings-{full,signing,offline,visitor}[-ar|-fr][-day][-phone] | P0.20 Settings | Signed in as Figma's sample (visitor: without Notifications and Log out); signing opens the Log out sheet | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#settings-").map(str::to_string))
    {
        use crate::screens::settings::Settings;
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let pc = use_pc();
        let sidebar = use_sidebar();
        let section = RwSignal::new("settings");
        let nothing = Callback::new(|_| ());
        let logged_out = Signal::stored(state == "signing" || state == "undo");
        let signed_in = Signal::stored(!matches!(state.as_str(), "visitor" | "signing" | "undo"));
        let offline = Signal::stored(state == "offline");
        let admin = Signal::stored(state == "admin");
        let screen = move || {
            view! {
                <Settings signed_in=signed_in offline=offline logged_out=logged_out on_undo=nothing
                    on_back=nothing on_terms=nothing on_github=nothing
                    on_sign_out=nothing on_delete=nothing
                    app_admin=admin
                    on_fonts=nothing />
            }
        };
        return view! {
            <main id="app">
                <Show when=move || pc.get() fallback=move || view! { <div class="settings-phone">{screen}</div> }>
                    <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
                </Show>
            </main>
        }
        .into_any();
    }
    // address: #me-{visitor,account,partial,loading,offline,error,long,full}[-qr][-ar|-fr][-day][-phone] | P0.17 Me | The visitor's Me, or Me signed in with Figma's sample profile in each state (full: a member, with the card; -qr opens its QR full screen on PC); Log in and Create an account open from it | lang day phone
    // address: #card-{full,loading,offline,long}[-ar|-fr][-day][-phone] | P0.18 Member card | Figma's sample card on the phone screen | lang day phone
    #[cfg(debug_assertions)]
    if let Some((is_card, rest)) = window().location().hash().ok().and_then(|h| {
        h.strip_prefix("#me-")
            .map(|r| (false, r.to_string()))
            .or_else(|| h.strip_prefix("#card-").map(|r| (true, r.to_string())))
    }) {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("visitor").to_string();
        for part in parts {
            match part {
                "qr" => {}
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        if state != "visitor" {
            let arabic = ui.lang.get_untracked() == Lang::Ar;
            account.session.set(Some(wameedh_supa::auth::Session {
                access_token: String::new(),
                refresh_token: String::new(),
                expires_at: None,
                user: wameedh_supa::auth::User {
                    id: String::new(),
                    email: None,
                },
            }));
            let profile = wameedh_supa::Profile {
                full_name: match (state.as_str(), arabic) {
                    ("long", _) => "Mohamed El Amine Abderrahmane Benabdelmoumene".into(),
                    (_, true) => "أمينة بلقاسم".into(),
                    _ => "Amina Belkacem".into(),
                },
                username: Some("amina.bk".into()),
                level: Some("L3".into()),
                group: Some("2".into()),
                left: if state == "partial" { 3 } else { 0 },
            };
            account.profile.set((state != "loading").then_some(profile));
            if is_card || state == "full" {
                account
                    .card
                    .set((state != "loading").then(|| wameedh_supa::card::MyCard {
                        member: true,
                        card: Some("W-0142".into()),
                        since: "2025-10-01".into(),
                        titles: vec![wameedh_supa::card::CardTitle {
                            name: "Media team".into(),
                            builtin: Some("media_team".into()),
                        }],
                    }));
            }
            if state == "error" {
                account
                    .profile_error
                    .set(Some(wameedh_core::ErrorCode::D503));
            }
        }
        let offline_sample = state == "offline";
        if is_card {
            return view! {
                <main id="app"><crate::screens::member_card::MemberCardScreen
                    offline=Signal::stored(offline_sample) on_back=Callback::new(|_| ()) /></main>
            }
            .into_any();
        }
        return view! { <main id="app"><AppShell account=account start_on_me=true offline_sample=offline_sample /></main> }
            .into_any();
    }
    // address: #audit-{full,loading,empty,error,entry}[-ar|-fr][-day][-phone] | P0.39 Audit log | entries like Figma's (34:5068) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#audit-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::audit::AuditPreview state=state /></main> }
            .into_any();
    }
    // address: #pq-{full,loading,empty,moving,delete,error,unloaded,admins,preview}[-ar|-fr][-day][-phone] | P0.40 Profile questions | Figma's questions (35:4970) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#pq-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::profile_questions::ProfileQuestionsPreview state=state /></main> }
            .into_any();
    }
    // address: #qe-{full,new,error,saving,saved,failed,field,hidden}[-ar|-fr][-day][-phone] | P0.41 Question editor | Figma's question (35:5193) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#qe-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::question_editor::QuestionEditorPreview state=state /></main> }
            .into_any();
    }
    // address: #boards-{full,empty,loading,error}[-ar|-fr][-day][-phone] | P0.38 Past boards | Figma's two boards (34:4920) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#boards-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::past_boards::PastBoardsPreview state=state /></main> }
            .into_any();
    }
    // address: #pp-{full,board,little,admin,loading,notfound,error,long}[-ar|-fr][-day][-phone] | P0.45 Public profile | Figma's Amina Belkacem (243:113852) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#pp-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::public_profile::PublicProfilePreview state=state /></main> }
            .into_any();
    }
    // address: #notify-{full,notitle,sending,sent,notsent,received}[-ar|-fr][-day][-phone] | P0.46 Send a notification | Figma's twelve who missed three sessions (243:114666) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#notify-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::notify::NotifyPreview state=state /></main> }
            .into_any();
    }
    // address: #past-{full,add,edit,saved,empty,notsaved,loading}[-ar|-fr][-day][-phone] | P0.47 Past years | Figma's 2022–2023 board (330:142603) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#past-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::past_years::PastYearsPreview state=state /></main> }
            .into_any();
    }
    // address: #handover-{full,choose,all,confirm,set,done,left,notsaved}[-ar|-fr][-day][-phone] | P0.48 Handover | Figma's Handover 2027 (408:177283 to 408:177774) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#handover-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::handover::HandoverPreview state=state /></main> }
            .into_any();
    }
    // address: #close-{full,closing,closed,error}[-ar|-fr][-day][-phone] | P0.31b Close the account | Figma's Rayan Boudiaf (415:93345) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#close-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::close_account::CloseAccountPreview state=state /></main> }
            .into_any();
    }
    // address: #unlock-{full,unlocking,error,done}[-ar|-fr][-day][-phone] | P0.42 Unlock an answer | Figma's Amina Belkacem (35:5410) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#unlock-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::unlock::UnlockPreview state=state /></main> }
            .into_any();
    }
    // address: #aud-{full,nobody,unfinished,error,picked}[-ar|-fr][-day][-phone] | P0.43 Audience rule editor | Figma's Embedded Systems (35:5524) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#aud-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::audience::AudiencePreview state=state /></main> }
            .into_any();
    }
    // address: #suspend-{full,ban,suspending,error,done}[-ar|-fr][-day][-phone] | P0.36 Suspend or ban | Figma's Amina Belkacem (34:4627) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#suspend-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::suspend::SuspendPreview state=state /></main> }
            .into_any();
    }
    // address: #ul-{full,both,nosize,saved,none,loading,error,failed}[-ar|-fr][-day][-phone] | P5.14 Upload limits | 38.4 of 100 GB used (381:33745) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#ul-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::upload_limits::UploadLimitsPreview state=state /></main> }
            .into_any();
    }
    // address: #np-{full,find,reason,added,change,error,empty,loading}[-ar|-fr][-day][-phone] | P5.11 Don't want to appear in posts | Figma's four people (175:101613) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#np-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::no_posts::NoPostsPreview state=state /></main> }
            .into_any();
    }
    // address: #picture-{full,member,unknown,loading,gone,saved,unsaved,offline,hidden,video,playing,lost,bad}[-ar|-fr][-day][-phone] | P5.04 Picture | Figma's picture, the 18th of 61 (163:3703) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#picture-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::picture::PicturePreview state=state /></main> }
            .into_any();
    }
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#names-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::guest_names::GuestNamesPreview state=state /></main> }
            .into_any();
    }
    // address: #review-{full,grid,gridfilter,filter,select,rated,hidden,comment,done,none,loading,error,unsaved,offline,video}[-ar|-fr][-day][-phone] | P5.03 Review | Figma's 61 pictures, 43 not rated (162:3428) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#review-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::review::ReviewPreview state=state /></main> }
            .into_any();
    }
    // address: #upload-{where,noalbum,other,over,check,big,wrong,going,video,failed,drive,offline,done,member,loading,error}[-ar|-fr][-day][-phone] | P5.02 Upload pictures | Figma's 12 pictures (160:1138) and 7 files (161:1353) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#upload-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("where").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::upload_media::UploadPreview state=state /></main> }
            .into_any();
    }
    // address: #media-{full,menu,loading,empty,error,offline,long,searchworkshop,searchperson,searchdate,searchall,searchany,searchnone,searchnothing,searchloading,searcherror,export,exportpictures,exportzip,exportready,exporterror,exportlist}[-ar|-fr][-day][-phone] | P5.01 Media | Figma's five albums (157:425) | lang day phone
    // address: #album-{full,member,loading,session,error,offline,filter,filtered,filternone,filterrating}[-ar|-fr][-day][-phone] | P5.01 an album | Figma's Embedded Systems (157:313) | lang day phone
    #[cfg(debug_assertions)]
    if let Some((album, rest)) = window().location().hash().ok().and_then(|h| {
        h.strip_prefix("#media-")
            .map(|r| (false, r.to_string()))
            .or_else(|| h.strip_prefix("#album-").map(|r| (true, r.to_string())))
    }) {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::media::MediaPreview state=state album=album /></main> }
            .into_any();
    }
    // address: #grant-{full,add,take,error}[-ar|-fr][-day][-phone] | P0.35 Right to grant powers | Figma's abdallah and Mahdi Haddad (34:4502) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#grant-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::grant_right::GrantRightPreview state=state /></main> }
            .into_any();
    }
    // address: #fonts-{full,pick,uploading,wrong,uploaded,applying,applied,all,reset,upload,uploadnone}[-ar|-fr][-day][-phone] | P0.44 Fonts | Noto Sans and Rubik uploaded (73:14296) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#fonts-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::fonts::FontsPreview state=state /></main> }
            .into_any();
    }
    // address: #titles-{full,new,noname,saving,saved,failed,delete}[-ar|-fr][-day][-phone] | P0.34 Titles | Figma's six titles, Media team open (34:4293) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#titles-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::titles::TitlesPreview state=state /></main> }
            .into_any();
    }
    // address: #powers-{full,loading,error}[-ar|-fr][-day][-phone] | P0.33 Powers list | Figma's rows (33:4557) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#powers-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::powers_list::PowersListPreview state=state /></main> }
            .into_any();
    }
    // address: #give-{person,titles,powers,where,review,giving,error,done}[-ar|-fr][-day][-phone] | P0.32 Give a title | Figma's Amina Belkacem and Media team (134:19832 to 134:21745) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#give-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::give_title::GiveTitlePreview state=state /></main> }
            .into_any();
    }
    // address: #manage-{full}[-ar|-fr][-day][-phone] | P1.10 Manage (phone) | the app admin's eleven tools (57:3214) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#manage-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::manage::ManagePreview state=state /></main> }
            .into_any();
    }
    // address: #wm-{full,empty,loading,error,deleted,deletefailed}[-ar|-fr][-day][-phone] | P1.22 Workshop management | Figma's two drafts (453:43182) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wm-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_management::WorkshopManagementPreview screen="wm" state=state /></main> }
            .into_any();
    }
    // address: #nw-{full,creating,noname,taken,error}[-ar|-fr][-day][-phone] | P1.11 New workshop | Figma's names (57:3323) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#nw-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_management::WorkshopManagementPreview screen="nw" state=state /></main> }
            .into_any();
    }
    // address: #we-{full,loading,error,allfilled,more,tickets,ticketpick,ticketsent,ticketall,ticketfailed}[-ar|-fr][-day][-phone] | P1.12 Workshop editor | Figma's Embedded Systems (57:3436) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#we-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="we" state=state /></main> }
            .into_any();
    }
    // address: #wb-{full,saving,saved,notsaved,toolong,noname,offline}[-ar|-fr][-day][-phone] | P1.13 Basics | Figma's Embedded Systems (453:4939) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wb-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wb" state=state /></main> }
            .into_any();
    }
    // address: #wk-{full,empty,uploading,changing,stopped,big,wrong,refused,removed,notremoved,offline,readonly}[-ar|-fr][-day][-phone] | P1.13 Artwork | A stand-in picture on Embedded Systems (931:98278) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wk-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wk" state=state /></main> }
            .into_any();
    }
    // address: #wa-{full,nobody,saving,notsaved,and}[-ar|-fr][-day][-phone] | P1.14 Audience | Figma's Embedded Systems (453:198) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wa-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wa" state=state /></main> }
            .into_any();
    }
    // address: #ws-{full,empty,delete,saving,notsaved}[-ar|-fr][-day][-phone] | P1.15 Sessions and rooms | Figma's Embedded Systems (453:10131) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#ws-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="ws" state=state /></main> }
            .into_any();
    }
    // address: #wse-{full,taken,endbefore,saving}[-ar|-fr][-day][-phone] | P1.15 Session editor | Figma's Embedded Systems (453:10378) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wse-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wse" state=state /></main> }
            .into_any();
    }
    // address: #wdt-{full,endbefore}[-ar|-fr][-day][-phone] | P1.16 Date and time | Figma's Embedded Systems (453:20620) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wdt-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wdt" state=state /></main> }
            .into_any();
    }
    // address: #wsc-{full,noseats,more,saving,notsaved,date,hours}[-ar|-fr][-day][-phone] | P1.18 Seats and closing | Figma's Embedded Systems (453:27772) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wsc-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wsc" state=state /></main> }
            .into_any();
    }
    // address: #wf-{full,none,delete,notsaved,menu}[-ar|-fr][-day][-phone] | P1.19 Application form | Figma's Embedded Systems (59:3762) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wf-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wf" state=state /></main> }
            .into_any();
    }
    // address: #wp-{missing,publishing,failed,published}[-ar|-fr][-day][-phone] | P1.23 Publish | Figma's Embedded Systems, artwork and content missing (59:4298) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wp-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_editor::WorkshopEditorPreview screen="wp" state=state /></main> }
            .into_any();
    }
    // address: #wh-{full,visitor,nothing,loading,offline,error,long,several,month}[-ar|-fr][-day][-phone] | P1.01 Workshops | Figma's week of 6 Dec (73:27439, 73:26936) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wh-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshops_home::WorkshopsHomePreview state=state /></main> }
            .into_any();
    }
    // address: #search-{full,recent,none,searching,offline,error}[-ar|-fr][-day][-phone] | P1.02 Search | Figma's stm32 (53:1995, 453:93698) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#search-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::search::SearchPreview state=state /></main> }
            .into_any();
    }
    // address: #wpg-{full,nopicture,members,chosen,set,closed,past,long,applied,waitlist,seatsfull,accepted,offline,loading,error,gone}[-ar|-fr][-day][-phone] | P1.03 Workshop page | Figma's Embedded Systems (55:1796, 55:3008) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#wpg-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_page::WorkshopPagePreview state=state /></main> }
            .into_any();
    }
    // address: #ap-{full,error,uploading,sending,notsent,offline,closed,sent,waiting,loading,loaderror,onetap}[-ar|-fr][-day][-phone] | P1.04 Apply | Figma's Embedded Systems form (56:2224, 140:8864); onetap has no questions | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#ap-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_page::WorkshopPagePreview state=state apply=true /></main> }
            .into_any();
    }
    // address: #st-{full,accepted,waiting,declined,withdrawing,withdrawingfailed,withdrawn,loading,error,offline}[-ar|-fr][-day][-phone] | P1.05 Application status | Figma's Embedded Systems (56:2500, 453:33172) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#st-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::workshop_page::WorkshopPagePreview state=format!("status:{state}") apply=true /></main> }
            .into_any();
    }
    // address: #tickets-{full,empty,loading,offline,error}[-ar|-fr][-day][-phone] | P1.06 My tickets | Figma's tickets on 7 Dec (56:2656, 453:71242) | lang day phone
    // address: #ticket-{full,open,offline,checked,loading}[-ar|-fr][-day][-phone] | P1.07 Ticket | Figma's Embedded Systems (377:103089, 453:80554) | lang day phone
    #[cfg(debug_assertions)]
    if let Some((one, rest)) = window().location().hash().ok().and_then(|h| {
        h.strip_prefix("#tickets-")
            .map(|r| (false, r.to_string()))
            .or_else(|| h.strip_prefix("#ticket-").map(|r| (true, r.to_string())))
    }) {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::tickets::TicketsPreview one=one state=state /></main> }
            .into_any();
    }
    // address: #up-all[-ar|-fr][-day][-phone] | P1.24 Upload states | Figma's five rows (453:47038) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#up-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let _ = parts.next();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::apply_form::UploadStatesPreview /></main> }
            .into_any();
    }
    // address: #person-{full,titles,powers,loading,error,long,log,note,posts,postson,postserror,postslog}[-ar|-fr][-day][-phone] | P0.31 Person | Figma's Amina Belkacem (73:13663) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#person-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::person::PersonPreview state=state /></main> }
            .into_any();
    }
    // address: #people-{full,empty,nopower,loading,error,offline,long,same}[-ar|-fr][-day][-phone] | P0.30 People | Figma's sample people, Amina picked (same: the two Rayan accounts, the new one picked) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#people-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><crate::screens::people::PeoplePreview state=state /></main> }
            .into_any();
    }
    // address: #verify-{full,sent,wrong,expired,verifying,resent,offline,many}[-ar|-fr][-day][-phone] | P0.12 Verify your email | Figma's sample answers; `sent` counts down from 0:42 | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#verify-").map(str::to_string))
    {
        use crate::screens::verify_email::{VerifyEmail, VerifyState};
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let code = RwSignal::new(if state == "sent" {
            String::new()
        } else {
            "482193".to_string()
        });
        let verify = RwSignal::new(match state.as_str() {
            "full" | "verifying" => VerifyState::Busy,
            "wrong" => VerifyState::Wrong,
            "expired" => VerifyState::Expired,
            "many" => VerifyState::TooMany,
            "server" => VerifyState::Failed(wameedh_core::ErrorCode::D500),
            _ => VerifyState::Idle,
        });
        let resent = RwSignal::new(state == "resent");
        let wait = if state == "sent" { 42_000.0 } else { 0.0 };
        let resend_at = Signal::stored(js_sys::Date::now() + wait);
        let offline = Signal::stored(state == "offline");
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><VerifyEmail email="example@gmail.com".to_string() code=code state=verify resent=resent
                resend_at=resend_at offline=offline on_verify=Callback::new(|_| ()) on_resend=nothing
                on_change_email=nothing on_back=nothing /></main>
        }
        .into_any();
    }
    // address: #forgot-{ident,sending,unknown,offline,code,wrong,expired,many,new,short,saving}[-ar|-fr][-day][-phone] | P0.14 Forgot password | Figma's samples; `code` and `many` count down from 0:42 | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#forgot-").map(str::to_string))
    {
        use crate::screens::forgot_password::{ForgotPassword, ResetState, ResetStep};
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("ident").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let st = state.as_str();
        let step = RwSignal::new(match st {
            "code" | "wrong" | "expired" | "many" => ResetStep::Code {
                account: String::new(),
                email: "am…bk@gmail.com".into(),
            },
            "new" | "short" | "saving" => {
                ResetStep::NewPassword(Box::new(wameedh_supa::auth::Session {
                    access_token: String::new(),
                    refresh_token: String::new(),
                    expires_at: None,
                    user: wameedh_supa::auth::User {
                        id: String::new(),
                        email: None,
                    },
                }))
            }
            _ => ResetStep::Identifier,
        });
        let reset = RwSignal::new(match st {
            "sending" | "saving" => ResetState::Busy,
            "unknown" => ResetState::Unknown,
            "wrong" => ResetState::Wrong,
            "expired" => ResetState::Expired,
            "many" => ResetState::TooMany,
            "short" => ResetState::Short,
            "notsent" => ResetState::Failed(wameedh_core::ErrorCode::N500),
            _ => ResetState::Idle,
        });
        let ident = RwSignal::new(
            if st == "unknown" {
                "amina.bkk"
            } else {
                "amina.bk"
            }
            .to_string(),
        );
        let code = RwSignal::new(
            match st {
                "wrong" | "expired" => "482193",
                _ => "482",
            }
            .to_string(),
        );
        let password = RwSignal::new(
            if st == "short" {
                "abcde"
            } else {
                "abcdefghijkl"
            }
            .to_string(),
        );
        let wait = if matches!(st, "code" | "wrong" | "many") {
            42_000.0
        } else {
            0.0
        };
        let resend_at = Signal::stored(js_sys::Date::now() + wait);
        let offline = Signal::stored(st == "offline");
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><ForgotPassword step=step state=reset ident=ident code=code password=password
                resend_at=resend_at offline=offline on_send=nothing on_check=Callback::new(|_| ())
                on_save=nothing on_back=nothing /></main>
        }
        .into_any();
    }
    // address: #signin[-ar|-fr][-day][-phone] | P0.15 Sign-in-needed sheet | Open over an empty page (the screen behind comes with P1) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#signin").map(str::to_string))
    {
        use crate::screens::sign_in_sheet::{NeedsAccount, SignInSheet};
        for part in rest.split('-') {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let open = RwSignal::new(false);
        request_animation_frame(move || open.set(true));
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><SignInSheet open=open action=NeedsAccount::Apply on_log_in=nothing on_create=nothing /></main>
        }
        .into_any();
    }
    // address: #login-live | P0.10 Log in | The real form against the Supabase project baked into the build (D-503 without one); the answer is logged to the console | lang day phone
    #[cfg(debug_assertions)]
    if window().location().hash().ok().as_deref() == Some("#login-live") {
        use crate::screens::log_in::{LogIn, LoginOutcome, LoginState, attempt, offline_signal};
        let ident = RwSignal::new(String::new());
        let password = RwSignal::new(String::new());
        let login = RwSignal::new(LoginState::Idle);
        let submit = Callback::new(move |(i, p): (String, String)| {
            login.set(LoginState::Busy);
            leptos::task::spawn_local(async move {
                let outcome = attempt(i, p).await;
                web_sys::console::log_1(&format!("{outcome:?}").into());
                login.set(match outcome {
                    LoginOutcome::Stay(s) => s,
                    _ => LoginState::Idle,
                });
            });
        });
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><LogIn ident=ident password=password state=login offline=offline_signal()
                on_submit=submit on_back=nothing on_forgot=nothing on_create=nothing /></main>
        }
        .into_any();
    }
    // address: #login-{full,error,loading,offline,unknown,many} | P0.10 Log in | Figma's sample answers; the form works (Enter, Back, links do nothing here) | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#login-").map(str::to_string))
    {
        use crate::screens::log_in::{LogIn, LoginState};
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("full").to_string();
        for part in parts {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        let offline = state == "offline";
        let filled = !offline;
        let ident = RwSignal::new(if filled {
            "abdallah".to_string()
        } else {
            String::new()
        });
        let password = RwSignal::new(if filled {
            "0123456789".to_string()
        } else {
            String::new()
        });
        let login = RwSignal::new(match state.as_str() {
            "error" => LoginState::Wrong { tries: 1 },
            "loading" => LoginState::Busy,
            "unknown" => LoginState::Unknown,
            "many" => LoginState::Locked,
            "server" => LoginState::Failed(wameedh_core::ErrorCode::D500),
            _ => LoginState::Idle,
        });
        let nothing = Callback::new(|_| ());
        return view! {
            <main id="app"><LogIn ident=ident password=password state=login offline=offline
                on_submit=Callback::new(move |_| login.set(LoginState::Busy))
                on_back=nothing on_forgot=nothing on_create=nothing /></main>
        }
        .into_any();
    }
    // address: #notfound | P0.03 404 | The cold solder joint page | lang day phone
    // `#notfound-ar-day` (debug builds) opens P0.03; `-phone` lays it out 393 wide.
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#notfound").map(str::to_string))
    {
        for part in rest.split('-').skip(1) {
            match part {
                "day" => ui.theme.set(Theme::Frostlight),
                "phone" => {
                    if let Some(b) = document().body() {
                        let _ = b.set_attribute("data-frame", "phone");
                    }
                }
                tag => {
                    if let Some(l) = Lang::from_tag(tag) {
                        ui.lang.set(l)
                    }
                }
            }
        }
        return view! { <main id="app"><NotFound on_back=Callback::new(|_| ()) /></main> }
            .into_any();
    }
    // address: #launch-{0,150,300,600} | P0.01 Launch | The launch flash frozen at that moment, in ms (any number works) |
    // `#launch-150` (debug builds) holds the launch flash at 150 ms, to compare with
    // the Figma frame of that moment.
    #[cfg(debug_assertions)]
    if let Some(ms) = window().location().hash().ok().and_then(|h| {
        h.strip_prefix("#launch-")
            .and_then(|m| m.parse::<u32>().ok())
    }) {
        let held = format!("--held: -{ms}ms");
        return view! { <main id="app" class="held" style=held><Launch on_done=Callback::new(|_| ()) /></main> }.into_any();
    }

    // P0.01 first; P0.02 until the terms are agreed on this device; then the app
    // (the phone shell, P0.04; the PC shell, P0.05, comes next).
    let stage = RwSignal::new(Stage::Launch);
    // Changes only when entering or leaving P0.02 (with its terms page), or the app.
    let part = Memo::new(move |_| match stage.get() {
        Stage::Terms => Stage::FirstOpening,
        other => other,
    });
    let after_launch = move || {
        if prefs::agreed() {
            Stage::App
        } else {
            Stage::FirstOpening
        }
    };
    view! {
        <main id="app">
            {move || match part.get() {
                // P0.02 stays mounted under the terms page, so the tick survives Go back.
                Stage::FirstOpening | Stage::Terms => view! {
                    <div style:display=move || if stage.get() == Stage::Terms { "none" } else { "contents" }>
                        <FirstOpening on_done=Callback::new(move |_| stage.set(Stage::App))
                            on_terms=Callback::new(move |_| stage.set(Stage::Terms)) />
                    </div>
                    <Show when=move || stage.get() == Stage::Terms>
                        <NotFound on_back=Callback::new(move |_| stage.set(Stage::FirstOpening)) />
                    </Show>
                }.into_any(),
                Stage::Launch => view! {
                    <Launch on_done=Callback::new(move |_| stage.set(after_launch())) />
                }.into_any(),
                // The shell (P0.04, P0.05); each tab's own screen comes with its phase.
                // Log in and Create an account open over it from Me (sign in lives in
                // Me) and come back there.
                Stage::App => view! { <AppShell account=account /> }.into_any(),
            }}
        </main>
    }
    .into_any()
}

/// Where the app is, inside the shell or on a full-screen step of signing in.
#[derive(Clone, PartialEq, Debug)]
enum Route {
    Tabs,
    LogIn,
    CreateAccount,
    /// P0.12, with the email the code went to.
    Verify(String),
    /// P0.13, right after the email is verified.
    Profile,
    /// P0.14, from "Forgot password?" on Log in.
    Forgot,
    /// P0.19, from Me.
    EditProfile,
    /// P0.20 on phone, from Me (PC shows it from the sidebar).
    Settings,
    /// P0.03, from Settings, Terms and conditions (a 404 page for now).
    Terms,
    /// P0.21, from the last row of Settings.
    DeleteAccount,
    /// P0.18 on phone, from Me's Member card row.
    MemberCard,
    /// P1.06 and P1.07, from Me or from an accepted application.
    Tickets,
    /// P1.02, from the phone's top bar or Ctrl K.
    Search,
}

/// Set while the person is on GitHub's page, so the app knows the address it comes
/// back to holds GitHub's answer.
const LINKING_KEY: &str = "wameedh.linking";

#[component]
fn AppShell(
    account: crate::session::Account,
    /// Debug addresses open straight on Me.
    #[prop(optional)]
    start_on_me: bool,
    /// Debug addresses show the offline state.
    #[prop(optional)]
    offline_sample: bool,
) -> impl IntoView {
    use crate::screens::complete_profile::{
        self as profile, CompleteProfile, Field, Photo, Purpose, SaveState,
    };
    use crate::screens::create_account::{self, CreateAccount, SignupOutcome, SignupState};
    use crate::screens::edit_profile::{ContactField, EditForm, EditProfile, EditState, Linked};
    use crate::screens::forgot_password::{self as forgot, ForgotPassword, ResetState, ResetStep};
    use crate::screens::log_in::{self, LogIn, LoginOutcome, LoginState, offline_signal};
    use crate::screens::me::Me;
    use crate::screens::verify_email::{self, VerifyEmail, VerifyOutcome, VerifyState};

    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let sidebar = use_sidebar();
    let route = RwSignal::new(Route::Tabs);
    let offline = if offline_sample {
        Signal::stored(true)
    } else {
        offline_signal()
    };
    let tab = RwSignal::new(if start_on_me {
        TabId::Me
    } else {
        TabId::Workshops
    });
    let pc_section = RwSignal::new(if start_on_me { "me" } else { "workshops" });
    // P1.01 Workshops: the week around `wh_around`, kept on the device for offline (the
    // week loaded last and when).
    use crate::screens::workshops_home::{Shows, WeekState, WorkshopsHome};
    let wh_today = {
        let d = js_sys::Date::new_0();
        wameedh_core::date::Day {
            year: d.get_full_year() as i32,
            month: (d.get_month() + 1) as u8,
            day: d.get_date() as u8,
        }
    };
    let wh_around = RwSignal::new(wh_today.iso());
    let wh_state = RwSignal::new(WeekState::Loading);
    let wh_chosen = RwSignal::new(None::<String>);
    let wh_loaded_at = RwSignal::new(None::<String>);
    let wh_store = move || window().local_storage().ok().flatten();
    // The view last chosen on this device.
    const WH_VIEW: &str = "wameedh.workshops.view";
    let wh_shows = RwSignal::new(
        wh_store()
            .and_then(|st| st.get_item(WH_VIEW).ok().flatten())
            .map(|k| Shows::from_key(&k))
            .unwrap_or_default(),
    );
    // All says what the reader applied to, so each account keeps its own copy.
    let wh_all_key = move || {
        format!(
            "wameedh.all.{}",
            account.session.with_untracked(|s| s
                .as_ref()
                .map_or("visitor".to_string(), |s| s.user.id.clone()))
        )
    };
    let load_wh = move || {
        let around = wh_around.get_untracked();
        let shows = wh_shows.get_untracked();
        leptos::task::spawn_local(async move {
            use wameedh_core::date::Day;
            use wameedh_supa::workshops::{Month, Week, WorkshopPage};
            let Some(supa) = crate::session::supa() else {
                wh_state.set(WeekState::Error("D-503".into()));
                return;
            };
            let session = account.session.get_untracked();
            let key = match shows {
                Shows::All => wh_all_key(),
                Shows::Week => "wameedh.week".into(),
                Shows::Month => "wameedh.month".into(),
            };
            let got = match shows {
                Shows::All => supa
                    .workshops_all(session.as_ref())
                    .await
                    .map(WeekState::All),
                Shows::Week => supa
                    .workshops_week(session.as_ref(), &around)
                    .await
                    .map(|w| WeekState::Ready(Box::new(w))),
                Shows::Month => supa
                    .workshops_month(session.as_ref(), &around)
                    .await
                    .map(|m| WeekState::Month(Box::new(m))),
            };
            // Stale: the view, the week or the month changed while this one loaded.
            if wh_around.get_untracked() != around || wh_shows.get_untracked() != shows {
                return;
            }
            match got {
                Ok(st) => {
                    let json = match &st {
                        WeekState::All(l) => serde_json::to_string(l).ok(),
                        WeekState::Ready(w) => serde_json::to_string(w).ok(),
                        WeekState::Month(m) => serde_json::to_string(m).ok(),
                        _ => None,
                    };
                    if let (Some(store), Some(json)) = (wh_store(), json) {
                        let d = js_sys::Date::new_0();
                        let _ = store.set_item(&key, &json);
                        let _ = store.set_item(
                            &format!("{key}.at"),
                            &format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
                        );
                    }
                    wh_state.set(st);
                }
                Err(code) => {
                    // Offline: the week or month loaded last, when it's this one.
                    let asked = Day::parse(&around);
                    let saved = wh_store()
                        .and_then(|st| st.get_item(&key).ok().flatten())
                        .and_then(|j| match shows {
                            Shows::All => serde_json::from_str::<Vec<WorkshopPage>>(&j)
                                .ok()
                                .map(WeekState::All),
                            Shows::Month => {
                                serde_json::from_str::<Month>(&j)
                                    .ok()
                                    .filter(|m| {
                                        matches!((Day::parse(&m.month), asked),
                                            (Some(f), Some(a)) if a.year == f.year && a.month == f.month)
                                    })
                                    .map(|m| WeekState::Month(Box::new(m)))
                            }
                            Shows::Week => {
                                serde_json::from_str::<Week>(&j)
                                    .ok()
                                    .filter(|w| {
                                        matches!((Day::parse(&w.first), asked),
                                            (Some(f), Some(a)) if a >= f && a < f.add_days(7))
                                    })
                                    .map(|w| WeekState::Ready(Box::new(w)))
                            }
                        });
                    match saved {
                        Some(st) if code == wameedh_core::ErrorCode::D503 => {
                            wh_loaded_at.set(
                                wh_store()
                                    .and_then(|s| s.get_item(&format!("{key}.at")).ok().flatten()),
                            );
                            wh_state.set(st);
                        }
                        _ => wh_state.set(WeekState::Error(code.as_str().into())),
                    }
                }
            }
        });
    };
    let wh_week = Callback::new(move |by: i32| {
        let Some(d) = wameedh_core::date::Day::parse(&wh_around.get_untracked()) else {
            return;
        };
        let next = if wh_shows.get_untracked() == Shows::Month {
            d.month_shift(by)
        } else {
            d.add_days(7 * by)
        };
        wh_around.set(next.iso());
        wh_chosen.set(None);
        wh_state.set(WeekState::Loading);
        load_wh();
    });
    let wh_retry = Callback::new(move |_| {
        wh_state.set(WeekState::Loading);
        load_wh();
    });
    // Loads when Workshops is first shown, after signing in or out, and on All, Week or Month;
    // the month opens on the chosen day's month, the week on the chosen day's week.
    Effect::new(move |was: Option<Shows>| {
        let _ = account.signed_in();
        let shows = wh_shows.get();
        if was.is_some_and(|w| w != shows) {
            if let Some(st) = wh_store() {
                let _ = st.set_item(WH_VIEW, shows.key());
            }
            if let Some(c) = wh_chosen.get_untracked() {
                wh_around.set(c);
            }
            wh_state.set(WeekState::Loading);
        }
        if tab.get() == TabId::Workshops || pc_section.get() == "workshops" {
            load_wh();
        }
        shows
    });
    // The workshops' pictures (P1.13): each asked for once, when its box or page shows. One
    // that couldn't be had shows nothing, and is asked for again at the next loading.
    let wk_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let wk_asked = StoredValue::new(std::collections::HashSet::<String>::new());
    provide_context(crate::screens::artwork::WorkshopPictures(
        crate::screens::media::Thumbs {
            urls: wk_urls,
            want: Callback::new(move |key: String| {
                if !wk_asked
                    .try_update_value(|a| a.insert(key.clone()))
                    .unwrap_or(false)
                {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let session = account.session.get_untracked();
                    let got = match (crate::session::supa(), key.split_once('/')) {
                        (Some(supa), Some((w, p))) => {
                            supa.workshop_picture(session.as_ref(), w, p).await.ok()
                        }
                        _ => None,
                    };
                    let url = got
                        .and_then(|b| crate::screens::public_profile::bytes_url(&b))
                        .unwrap_or_default();
                    if url.is_empty() {
                        wk_asked.update_value(|a| {
                            a.remove(&key);
                        });
                    }
                    wk_urls.update(|m| {
                        m.insert(key, url);
                    });
                });
            }),
        },
    ));
    let wk_try_again = move || {
        if wk_urls.with_untracked(|m| m.values().any(String::is_empty)) {
            wk_urls.update(|m| m.retain(|_, u| !u.is_empty()));
        }
    };
    Effect::new(move |_| {
        if wh_state.with(|s| matches!(s, WeekState::Loading)) {
            wk_try_again();
        }
    });
    // P1.03 the workshop page, opened from the week or the month; on PC the workshops of
    // what's shown are listed beside it. Apply asks a visitor to sign in first (P0.07).
    use crate::screens::sign_in_sheet::{NeedsAccount, SignInSheet};
    use crate::screens::workshop_page::{Listed, PageState as WpgState, WorkshopPageScreen};
    let wpg_open = RwSignal::new(None::<String>);
    let wpg_state = RwSignal::new(WpgState::Loading);
    let wpg_saved_at = RwSignal::new(None::<String>);
    let wpg_sign_in = RwSignal::new(false);
    // P1.04: the form's files go to the club's Drive as they are picked.
    use crate::screens::apply::{ApplyForm, ApplyState, upload_file};
    use crate::screens::apply_form::{Answers, Upload};
    let apply = ApplyForm::new(Answers::new(Callback::new(move |up: Upload| {
        match (crate::session::supa(), account.session.get_untracked()) {
            (Some(supa), Some(s)) => upload_file(supa, s, up),
            _ => (up.done)(Err("D-503".into())),
        }
    })));
    // The workshop its answers are for: another one starts empty.
    let apply_for = StoredValue::new(String::new());
    let load_wpg = move |id: String| {
        wk_try_again();
        wpg_state.set(WpgState::Loading);
        leptos::task::spawn_local(async move {
            let Some(supa) = crate::session::supa() else {
                wpg_state.set(WpgState::Error("D-503".into()));
                return;
            };
            let session = account.session.get_untracked();
            let got = supa.workshop_page(session.as_ref(), &id).await;
            if wpg_open.get_untracked().as_deref() != Some(id.as_str()) {
                return;
            }
            // Kept on the device per account, so a page seen once opens offline (55:2908).
            let key = format!(
                "wameedh.page.{}.{id}",
                session.as_ref().map_or("visitor", |s| s.user.id.as_str())
            );
            let store = window().local_storage().ok().flatten();
            wpg_saved_at.set(None);
            wpg_state.set(match got {
                Ok(p) => {
                    if let (Some(st), Ok(j)) = (&store, serde_json::to_string(&p)) {
                        let d = js_sys::Date::new_0();
                        let _ = st.set_item(&key, &j);
                        let _ = st.set_item(
                            &format!("{key}.at"),
                            &format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
                        );
                    }
                    WpgState::Ready(Box::new(p))
                }
                Err(wameedh_core::ErrorCode::D503)
                    if store
                        .as_ref()
                        .is_some_and(|st| st.get_item(&key).ok().flatten().is_some()) =>
                {
                    let st = store.as_ref().expect("checked above");
                    match st.get_item(&key).ok().flatten().and_then(|j| {
                        serde_json::from_str::<wameedh_supa::workshops::WorkshopPage>(&j).ok()
                    }) {
                        Some(p) => {
                            wpg_saved_at.set(Some(
                                st.get_item(&format!("{key}.at"))
                                    .ok()
                                    .flatten()
                                    .unwrap_or_default(),
                            ));
                            WpgState::Ready(Box::new(p))
                        }
                        None => WpgState::Error("D-503".into()),
                    }
                }
                Err(wameedh_core::ErrorCode::W404) => WpgState::NotFound,
                Err(code) => WpgState::Error(code.as_str().into()),
            });
        });
    };
    // P1.05: the reader's own application, over the same page.
    use crate::screens::application_status::{StatusForm, StatusState};
    let status = StatusForm::new();
    let see_status = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        status.state.set(StatusState::Loading);
        status.open.set(true);
        apply.open.set(false);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                status.state.set(StatusState::Error("D-503".into()));
                return;
            };
            let got = supa.my_application(&s, &p.id).await;
            if wpg_open.get_untracked().as_deref() != Some(p.id.as_str())
                && wpg_open.get_untracked() != p.slug
            {
                return;
            }
            status.state.set(match got {
                Ok(a) => {
                    let d = js_sys::Date::new_0();
                    status
                        .at
                        .set(format!("{:02}:{:02}", d.get_hours(), d.get_minutes()));
                    StatusState::Ready(a)
                }
                Err(code) => StatusState::Error(code.as_str().into()),
            });
        });
    });
    let withdraw = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        if status.busy.get_untracked() {
            return;
        }
        status.busy.set(true);
        status.failed.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                status.busy.set(false);
                status.failed.set(Some("D-503".into()));
                return;
            };
            let got = supa.withdraw_application(&s, &p.id).await;
            status.busy.set(false);
            match got {
                Ok(a) => {
                    status.confirm.set(false);
                    status.state.set(StatusState::Ready(a));
                    // The page behind offers Apply again.
                    if let Ok(new) = supa.workshop_page(Some(&s), &p.id).await
                        && matches!(wpg_state.get_untracked(), WpgState::Ready(now) if now.id == new.id)
                    {
                        wpg_state.set(WpgState::Ready(Box::new(new)));
                    }
                }
                Err(code) => status.failed.set(Some(code.as_str().into())),
            }
        });
    });
    // P1.02 Search: asks 300 ms after the last letter; a page opened from it goes back to it.
    use crate::screens::search::{Search, SearchForm, SearchState, remember, search_saved};
    let search = SearchForm::new();
    let search_turn = StoredValue::new(0u32);
    let from_search = StoredValue::new(false);
    let search_opening = StoredValue::new(false);
    let recent_key = move || {
        format!(
            "wameedh.search.{}",
            account.session.with_untracked(|s| s
                .as_ref()
                .map_or("visitor".to_string(), |s| s.user.id.clone()))
        )
    };
    let run_search = move |turn: u32| {
        leptos::task::spawn_local(async move {
            let words = search.words.get_untracked().trim().to_string();
            let when = search.when.get_untracked();
            let open = !search.open.with_untracked(String::is_empty);
            let session = account.session.get_untracked();
            let got = match crate::session::supa() {
                Some(supa) => {
                    supa.search_workshops(session.as_ref(), &words, &when, open)
                        .await
                }
                None => Err(wameedh_core::ErrorCode::D503),
            };
            // Something newer was asked meanwhile.
            if search_turn.get_value() != turn {
                return;
            }
            search.state.set(match got {
                Ok(l) => SearchState::Found(l),
                Err(wameedh_core::ErrorCode::D503) if offline.get_untracked() => {
                    use wameedh_supa::workshops::{Month, Week, WorkshopPage};
                    let saved =
                        |key: &str| wh_store().and_then(|st| st.get_item(key).ok().flatten());
                    let mut items = saved("wameedh.week")
                        .and_then(|j| serde_json::from_str::<Week>(&j).ok())
                        .map(|w| w.items)
                        .unwrap_or_default();
                    items.extend(
                        saved("wameedh.month")
                            .and_then(|j| serde_json::from_str::<Month>(&j).ok())
                            .map(|m| m.items)
                            .unwrap_or_default(),
                    );
                    // What the week and the month don't have already.
                    let all = saved(&wh_all_key())
                        .and_then(|j| serde_json::from_str::<Vec<WorkshopPage>>(&j).ok())
                        .unwrap_or_default();
                    for x in all
                        .iter()
                        .flat_map(crate::screens::workshops_home::page_items)
                    {
                        if !items
                            .iter()
                            .any(|y| y.workshop == x.workshop && y.day == x.day)
                        {
                            items.push(x);
                        }
                    }
                    SearchState::Found(search_saved(&items, &words, &when, open, wh_today))
                }
                Err(code) => SearchState::Error(code.as_str().into()),
            });
        });
    };
    let ask_search = move |wait: u64| {
        let turn = search_turn.get_value().wrapping_add(1);
        search_turn.set_value(turn);
        if !untrack(|| search.asks()) {
            search.state.set(SearchState::Recent);
            return;
        }
        search.state.set(SearchState::Searching);
        set_timeout(
            move || {
                if search_turn.try_get_value() == Some(turn) {
                    run_search(turn);
                }
            },
            std::time::Duration::from_millis(wait),
        );
    };
    Effect::new(move |_| {
        search.words.track();
        search.when.track();
        search.open.track();
        offline.track();
        if route.get() == Route::Search {
            ask_search(300);
        }
    });
    let open_search = Callback::new(move |_: ()| {
        search.words.set(String::new());
        search.when.set(String::new());
        search.open.set(String::new());
        search.recent.set(
            wh_store()
                .and_then(|st| st.get_item(&recent_key()).ok().flatten())
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default(),
        );
        tab.set(TabId::Workshops);
        if pc.get_untracked() {
            search_opening.set_value(true);
            pc_section.set("workshops");
        }
        wpg_open.set(None);
        route.set(Route::Search);
    });
    let wpg_go = Callback::new(move |id: String| {
        apply.open.set(false);
        status.open.set(false);
        wpg_open.set(Some(id.clone()));
        load_wpg(id);
    });
    let wpg_listed = Signal::derive(move || {
        let lang = ui.lang.get();
        let items = match wh_state.get() {
            WeekState::All(l) => {
                use crate::screens::workshops_home::{next_when, stands};
                return l
                    .into_iter()
                    .map(|p| Listed {
                        line: next_when(lang, &p).unwrap_or_else(|| stands(lang, &p)),
                        id: p.id,
                        name: p.name,
                    })
                    .collect();
            }
            WeekState::Ready(w) => w.items,
            WeekState::Month(m) => m.items,
            _ => Vec::new(),
        };
        let mut out: Vec<Listed> = Vec::new();
        for x in items {
            if out.iter().any(|l| l.id == x.workshop) {
                continue;
            }
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            let day = wameedh_core::date::Day::parse(&x.day).map(|d| d.short_with_weekday(lang));
            let line = [day, x.starts.clone(), x.room.clone()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(sep);
            out.push(Listed {
                id: x.workshop,
                name: x.name,
                line,
            });
        }
        out
    });
    let wpg_back = Callback::new(move |_| {
        wpg_open.set(None);
        if from_search.get_value() {
            from_search.set_value(false);
            search_opening.set_value(false);
            route.set(Route::Search);
        }
    });
    let wpg_week = Callback::new(move |_| {
        from_search.set_value(false);
        wpg_open.set(None);
    });
    let open_found = Callback::new(move |id: String| {
        let mut recent = search.recent.get_untracked();
        search.words.with_untracked(|w| remember(&mut recent, w));
        if let (Some(st), Ok(j)) = (wh_store(), serde_json::to_string(&recent)) {
            let _ = st.set_item(&recent_key(), &j);
        }
        search.recent.set(recent);
        wpg_go.run(id);
        from_search.set_value(true);
        route.set(Route::Tabs);
    });
    let wpg_from_week = Callback::new(move |id: String| {
        from_search.set_value(false);
        wpg_go.run(id);
    });
    let wpg_retry = Callback::new(move |_| {
        if let Some(id) = wpg_open.get_untracked() {
            load_wpg(id);
        }
    });
    // Apply: a visitor signs in first. The questions load once per workshop, so going back
    // and opening it again keeps the answers.
    let load_apply = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.state.set(ApplyState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                apply.state.set(ApplyState::Error("D-503".into()));
                return;
            };
            let got = supa.application_form(&s, &p.id).await;
            if apply_for.with_value(|a| *a != p.id) {
                return;
            }
            apply.state.set(match got {
                Ok(q) => {
                    apply.questions.set(q);
                    ApplyState::Asking
                }
                Err(code) => {
                    apply_for.set_value(String::new());
                    ApplyState::Error(code.as_str().into())
                }
            });
        });
    });
    let wpg_apply = Callback::new(move |_| {
        if !account.signed_in() {
            wpg_sign_in.set(true);
            return;
        }
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.waiting.set(p.status == "full");
        if apply_for.with_value(|a| *a != p.id) {
            apply.answers.clear();
            apply.questions.set(Vec::new());
            apply_for.set_value(p.id.clone());
            load_apply.run(());
        }
        apply.open.set(true);
    });
    let send_application = Callback::new(move |waiting: bool| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.state.set(ApplyState::Sending);
        leptos::task::spawn_local(async move {
            use wameedh_supa::workshops::Sent;
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                apply.state.set(ApplyState::NotSent("D-503".into()));
                return;
            };
            let answers = apply.answers.values.get_untracked();
            let got = supa.send_application(&s, &p.id, &answers, waiting).await;
            if apply_for.with_value(|a| *a != p.id) {
                return;
            }
            match got {
                Ok(Sent::Closed(at)) => apply.state.set(ApplyState::Closed(at)),
                Ok(sent) => {
                    apply.state.set(if sent == Sent::Waiting {
                        ApplyState::Waiting
                    } else {
                        ApplyState::Sent
                    });
                    apply.answers.clear();
                    // The page behind says "Applied".
                    if let Ok(p) = supa.workshop_page(Some(&s), &p.id).await
                        && wpg_open.get_untracked().is_some()
                    {
                        wpg_state.set(WpgState::Ready(Box::new(p)));
                    }
                }
                Err(code) => apply.state.set(ApplyState::NotSent(code.as_str().into())),
            }
        });
    });
    // Someone else on this device never sees the last person's answers.
    let applicant = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });
    Effect::new(move |before: Option<Option<String>>| {
        let now = applicant.get();
        if before.is_some_and(|b| b != now) {
            apply.open.set(false);
            status.open.set(false);
            apply.answers.clear();
            apply_for.set_value(String::new());
        }
        now
    });
    // Sent, then closed: the next time starts afresh.
    Effect::new(move |_| {
        if !apply.open.get()
            && matches!(
                apply.state.get_untracked(),
                ApplyState::Sent | ApplyState::Waiting | ApplyState::Error(_)
            )
        {
            apply_for.set_value(String::new());
        }
    });
    // P1.06 and P1.07: from Me the list, from an accepted application its ticket.
    let ticket_open: crate::screens::tickets::OpenTicket = RwSignal::new(None);
    let ticket_direct = RwSignal::new(false);
    let open_ticket = Callback::new(move |id: String| {
        account.load_tickets();
        ticket_direct.set(true);
        ticket_open.set(Some((id, None)));
        route.set(Route::Tickets);
    });
    let open_tickets = Callback::new(move |_| {
        account.load_tickets();
        ticket_direct.set(false);
        ticket_open.set(None);
        route.set(Route::Tickets);
    });
    let workshops_home = move |phone: bool| {
        view! {
            <Show when=move || wpg_open.get().is_some() fallback=move || view! {
                <WorkshopsHome state=wh_state phone=phone offline=offline loaded_at=wh_loaded_at
                    chosen=wh_chosen around=wh_around shows=wh_shows on_week=wh_week
                    on_open=wpg_from_week on_retry=wh_retry />
            }>
                <WorkshopPageScreen state=wpg_state phone=phone listed=wpg_listed on_open=wpg_go
                    on_back=wpg_back on_apply=wpg_apply on_retry=wpg_retry on_week=wpg_week
                    apply=apply offline=offline on_send=send_application on_apply_retry=load_apply
                    status=status on_see=see_status on_withdraw=withdraw on_ticket=open_ticket
                    saved_at=wpg_saved_at />
            </Show>
            <SignInSheet open=wpg_sign_in action=NeedsAccount::Apply
                on_log_in=Callback::new(move |_| route.set(Route::LogIn))
                on_create=Callback::new(move |_| route.set(Route::CreateAccount)) />
        }
    };
    // The phone's Manage tab shows for anyone holding a power (the app admin holds all).
    let who = Signal::derive(move || {
        if account.signed_in() && account.powers.with(|p| p.any()) {
            Who::PowerHolder
        } else if account.signed_in() {
            Who::Account
        } else {
            Who::Visitor
        }
    });
    let nothing = Callback::new(|_| ());

    // P0.30 People (PC, from Manage): the list when it opens, the picked person's card.
    use crate::screens::people::{CardState, People, PeopleState};
    let people_state = RwSignal::new(PeopleState::Loading);
    let people_loaded = RwSignal::new(false);
    let people_card = RwSignal::new(None::<CardState>);
    let people_picked = RwSignal::new(None::<String>);
    let people_at = RwSignal::new(String::new());
    let catalogue = RwSignal::new(wameedh_supa::people::Catalogue::default());
    let load_people = move || {
        people_state.set(PeopleState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                people_state.set(PeopleState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.people_list(&s).await {
                Ok(list) => {
                    let d = js_sys::Date::new_0();
                    people_at.set(format!("{:02}:{:02}", d.get_hours(), d.get_minutes()));
                    if people_picked.get_untracked().is_none() {
                        people_picked.set(list.first().map(|p| p.id.clone()));
                    }
                    people_state.set(PeopleState::Ready(list));
                    people_loaded.set(true);
                }
                Err(wameedh_core::ErrorCode::A403) => people_state.set(PeopleState::Blocked),
                Err(code) => people_state.set(PeopleState::Error(code.as_str().into())),
            }
        });
    };
    // The phone's Manage tab (P1.10) opens a tool in place: People for now.
    use crate::screens::shell::Tool;
    let phone_tool = RwSignal::new(None::<Tool>);
    // P0.31 Person, opened from People (Open on PC, a row on a phone).
    use crate::screens::person::{PageState, Person as PersonPage, PersonTab};
    let person_open = RwSignal::new(None::<String>);
    let person_state = RwSignal::new(PageState::Loading);
    // P0.36: may I suspend the open person, and are they suspended or banned.
    let person_standing = RwSignal::new(wameedh_supa::people::Standing::default());
    let suspend_open = RwSignal::new(false);
    // P0.42 Unlock an answer: which answer, the dialog, and the line after unlocking.
    let unlock_key = RwSignal::new(None::<String>);
    let unlock_open = RwSignal::new(false);
    let unlock_state = RwSignal::new(crate::screens::unlock::UnlockState::Idle);
    let unlock_done = RwSignal::new(false);
    let suspend_state = RwSignal::new(crate::screens::suspend::SuspendState::Idle);
    let suspend_ending = RwSignal::new(false);
    // P0.31b: may I close the open person's account, and what closing it says.
    let person_closing = RwSignal::new(wameedh_supa::people::Closing::default());
    let close_open = RwSignal::new(false);
    let close_state = RwSignal::new(crate::screens::close_account::CloseState::Confirm);
    let person_tab = RwSignal::new(PersonTab::Person);
    // A done line under the Person page's tabs (Send a notification, 242:113261).
    let person_done = RwSignal::new(None::<String>);
    // Choosing a section or a tab again closes the person and the tool.
    Effect::new(move |_| {
        pc_section.track();
        person_open.set(None);
    });
    Effect::new(move |_| {
        tab.track();
        person_open.set(None);
        phone_tool.set(None);
    });
    Effect::new(move |_| {
        let wanted = pc_section.get() == "people" || phone_tool.get() == Some(Tool::People);
        if wanted && !people_loaded.get_untracked() {
            load_people();
        }
    });
    let load_person = move |id: String| {
        person_state.set(PageState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                person_state.set(PageState::Error("D-503".into()));
                return;
            };
            person_standing.set(Default::default());
            let got = supa.person_page(&s, &id).await;
            let standing = supa.standing_of(&s, &id).await.unwrap_or_default();
            let closing = supa.account_closing(&s, &id).await.unwrap_or_default();
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                person_standing.set(standing);
                person_closing.set(closing);
                person_state.set(match got {
                    Ok(p) => PageState::Ready(Box::new(p)),
                    Err(code) => PageState::Error(code.as_str().into()),
                });
            }
        });
    };
    let open_person = Callback::new(move |id: String| {
        person_tab.set(PersonTab::Person);
        person_done.set(None);
        unlock_done.set(false);
        people_picked.set(Some(id.clone()));
        person_open.set(Some(id.clone()));
        load_person(id);
    });
    // Name and line as People shows them, while the page loads or if it fails.
    let person_known = Signal::derive(move || {
        let lang = ui.lang.get();
        let id = person_open.get().unwrap_or_default();
        people_state.with(|s| match s {
            PeopleState::Ready(list) => list
                .iter()
                .find(|p| p.id == id)
                .map(|p| {
                    (
                        p.full_name.clone(),
                        crate::screens::people::person_line(lang, p, false),
                    )
                })
                .unwrap_or_default(),
            _ => Default::default(),
        })
    });
    // P0.32 Give a title: from People (with or without a person) and the Person page.
    use crate::screens::give_title::{GiveRequest, GiveState, GiveTitle};
    let giving = RwSignal::new(None::<Option<String>>);
    let give_state = RwSignal::new(GiveState::Idle);
    let givable = RwSignal::new(None::<Vec<wameedh_supa::people::GivableTitle>>);
    let gives_titles = Signal::derive(move || account.powers.with(|p| p.get("titles").edit));
    // Step 3 lists the powers from the catalogue: Give a title fetches it too, in case
    // People's own load didn't bring it, and says so when it can't.
    let catalogue_error = RwSignal::new(None::<String>);
    let fetch_catalogue = move || {
        catalogue_error.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                catalogue_error.set(Some("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty()) {
                match supa.power_catalogue(&s).await {
                    Ok(c) => catalogue.set(c),
                    Err(code) => catalogue_error.set(Some(code.as_str().into())),
                }
            }
        });
    };
    let open_give = Callback::new(move |who: Option<String>| {
        give_state.set(GiveState::Idle);
        givable.set(None);
        giving.set(Some(who));
        fetch_catalogue();
        if !people_loaded.get_untracked() {
            load_people();
        }
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                return;
            };
            if let Ok(list) = supa.titles_to_give(&s).await {
                givable.set(Some(list));
            }
        });
    });
    Effect::new(move |_| {
        pc_section.track();
        tab.track();
        giving.set(None);
    });
    let give_now = Callback::new(move |r: GiveRequest| {
        give_state.set(GiveState::Giving);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                give_state.set(GiveState::Failed("D-503".into()));
                return;
            };
            match supa
                .give_titles(&s, &r.person, &r.titles, &r.extras, &r.cuts, None, r.lasts)
                .await
            {
                Ok(()) => {
                    give_state.set(GiveState::Done);
                    // The list and the card show the new titles.
                    load_people();
                    people_picked.set(Some(r.person.clone()));
                }
                Err(code) => give_state.set(GiveState::Failed(code.as_str().into())),
            }
        });
    });
    let give_screen = move |phone: bool| {
        let start = giving.get_untracked().flatten();
        let people_now = Signal::derive(move || match people_state.get() {
            PeopleState::Ready(list) => Some(list),
            _ => None,
        });
        let d = js_sys::Date::new_0();
        let today = (d.get_full_year() as i32, d.get_month() + 1);
        match start {
            Some(id) => view! {
                <GiveTitle people=people_now titles=givable catalogue=catalogue start_person=id today=today
                    state=give_state phone=phone on_give=give_now catalogue_error=catalogue_error on_retry_catalogue=Callback::new(move |_| fetch_catalogue())
                    on_cancel=Callback::new(move |_| giving.set(None))
                    on_open_profile=Callback::new(move |id: String| { giving.set(None); open_person.run(id) }) />
            }.into_any(),
            None => view! {
                <GiveTitle people=people_now titles=givable catalogue=catalogue today=today
                    state=give_state phone=phone on_give=give_now catalogue_error=catalogue_error on_retry_catalogue=Callback::new(move |_| fetch_catalogue())
                    on_cancel=Callback::new(move |_| giving.set(None))
                    on_open_profile=Callback::new(move |id: String| { giving.set(None); open_person.run(id) }) />
            }.into_any(),
        }
    };
    // P0.38 Past boards: Ctrl K "Past boards", inside Club, for everyone (Club isn't built yet).
    use crate::screens::past_boards::{BoardsState, PastBoards};
    let boards_open = RwSignal::new(false);
    let boards_state = RwSignal::new(BoardsState::Loading);
    let load_boards = move || {
        boards_state.set(BoardsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                boards_state.set(BoardsState::Error("D-503".into()));
                return;
            };
            match supa.past_boards(&s).await {
                Ok(b) => boards_state.set(BoardsState::Ready(b)),
                Err(code) => boards_state.set(BoardsState::Error(code.as_str().into())),
            }
        });
    };
    Effect::new(move |_| {
        if pc_section.get() != "club" {
            boards_open.set(false);
        }
    });
    // P0.45 Public profile: a name in Past boards opens it (People search, teams and tags
    // join with their phases). The photo comes through the server once the profile says
    // there is one.
    use crate::screens::public_profile::{ProfileState, PublicProfileScreen};
    let profile_open = RwSignal::new(None::<String>);
    let profile_state = RwSignal::new(ProfileState::Loading);
    let profile_photo = RwSignal::new(None::<String>);
    let load_profile = move |id: String| {
        profile_state.set(ProfileState::Loading);
        if let Some(old) = profile_photo.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&old);
        }
        profile_photo.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                profile_state.set(ProfileState::Error("D-503".into()));
                return;
            };
            match supa.public_profile(&s, &id).await {
                Ok(p) => {
                    let photo = p.photo;
                    profile_state.set(ProfileState::Ready(p));
                    if photo && let Ok(Some(bytes)) = supa.photo(&s, &id).await {
                        profile_photo.set(crate::screens::public_profile::bytes_url(&bytes));
                    }
                }
                Err(wameedh_core::ErrorCode::W404) => profile_state.set(ProfileState::NotFound),
                Err(code) => profile_state.set(ProfileState::Error(code.as_str().into())),
            }
        });
    };
    let open_public = Callback::new(move |id: String| {
        profile_open.set(Some(id.clone()));
        load_profile(id);
    });
    Effect::new(move |_| {
        if pc_section.get() != "club" {
            profile_open.set(None);
        }
    });
    // P0.40 Profile questions: Ctrl K "Profile questions", under Settings (Figma lights
    // Settings in the sidebar), for the app admin. Reorders show at once and go back if
    // they don't save; a delete goes once the database says so.
    use crate::screens::profile_questions::{
        ListsState, MEMBERS, ProfileQuestions, reordered, without,
    };
    let pq_open = RwSignal::new(false);
    let pq_state = RwSignal::new(ListsState::Loading);
    let pq_list = RwSignal::new(MEMBERS);
    let pq_failed = RwSignal::new(None::<(String, String)>);
    let load_pq = move || {
        pq_state.set(ListsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_state.set(ListsState::Error("D-503".into()));
                return;
            };
            match supa.profile_lists(&s).await {
                Ok(l) => pq_state.set(ListsState::Ready(l)),
                Err(code) => pq_state.set(ListsState::Error(code.as_str().into())),
            }
        });
    };
    let pq_reorder = Callback::new(move |(list, keys): (String, Vec<String>)| {
        let ListsState::Ready(before) = pq_state.get_untracked() else {
            return;
        };
        pq_state.set(ListsState::Ready(reordered(&before, &list, &keys)));
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_state.set(ListsState::Ready(before));
                pq_failed.set(Some(("order".into(), "D-503".into())));
                return;
            };
            if let Err(code) = supa.reorder_profile(&s, &list, &keys).await {
                pq_state.set(ListsState::Ready(before));
                pq_failed.set(Some(("order".into(), code.as_str().into())));
            }
        });
    });
    let pq_delete = Callback::new(move |(list, key): (String, String)| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_failed.set(Some(("delete".into(), "D-503".into())));
                return;
            };
            match supa.delete_profile_item(&s, &list, &key).await {
                Ok(()) => pq_state.update(|st| {
                    if let ListsState::Ready(l) = st {
                        *l = without(l, &list, &key);
                    }
                }),
                Err(code) => pq_failed.set(Some(("delete".into(), code.as_str().into()))),
            }
        });
    });
    // P0.41 Question editor: from Add question, Edit or a row; Save reloads the list and
    // keeps the editor on what was saved.
    use crate::screens::question_editor::{Editing, EditorState, QuestionEditor};
    let pq_editing = RwSignal::new(None::<Editing>);
    let qe_state = RwSignal::new(EditorState::Idle);
    let editing_of = move |list: &str, key: &str, l: &wameedh_supa::people::ProfileLists| {
        if list == crate::screens::profile_questions::ADMINS {
            l.fields
                .iter()
                .find(|f| f.key == key)
                .cloned()
                .map(|f| Editing::Field(Some(f)))
        } else {
            l.questions
                .iter()
                .find(|q| q.key == key)
                .cloned()
                .map(|q| Editing::Question(Some(q)))
        }
    };
    let pq_add = Callback::new(move |_| {
        qe_state.set(EditorState::Idle);
        pq_editing.set(Some(
            if pq_list.get_untracked() == crate::screens::profile_questions::ADMINS {
                Editing::Field(None)
            } else {
                Editing::Question(None)
            },
        ));
    });
    let pq_edit = Callback::new(move |key: String| {
        let ListsState::Ready(l) = pq_state.get_untracked() else {
            return;
        };
        qe_state.set(EditorState::Idle);
        pq_editing.set(editing_of(pq_list.get_untracked(), &key, &l));
    });
    let qe_save = Callback::new(move |(list, item): (String, serde_json::Value)| {
        qe_state.set(EditorState::Saving);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                qe_state.set(EditorState::Failed("D-503".into()));
                return;
            };
            match supa.save_profile_item(&s, &list, item).await {
                Ok(key) => {
                    if let Ok(l) = supa.profile_lists(&s).await {
                        if let Some(e) = editing_of(&list, &key, &l) {
                            pq_editing.set(Some(e));
                        }
                        pq_state.set(ListsState::Ready(l));
                    }
                    qe_state.set(EditorState::Saved);
                }
                Err(code) => qe_state.set(EditorState::Failed(code.as_str().into())),
            }
        });
    });
    let qe_remove = Callback::new(move |(list, key): (String, String)| {
        pq_editing.set(None);
        pq_delete.run((list, key));
    });
    // P0.44 Fonts: Ctrl K "Fonts", under Settings, for the app admin. Apply and Reset
    // reach everyone at their next opening, this app included.
    use crate::screens::fonts::{Fonts, FontsState, upload_font};
    let fonts_open = RwSignal::new(false);
    let fonts_settings = RwSignal::new(wameedh_supa::fonts::FontSettings::default());
    let fonts_state = RwSignal::new(FontsState::Idle);
    let load_fonts = move || {
        leptos::task::spawn_local(async move {
            if let Some(supa) = crate::session::supa()
                && let Ok(f) = supa.font_settings().await
            {
                fonts_settings.set(f);
            }
        });
    };
    let fonts_upload = Callback::new(
        move |(file, scripts, kinds): (web_sys::File, Vec<String>, Vec<String>)| {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                fonts_state.set(FontsState::UploadFailed(file.name(), "D-503".into()));
                return;
            };
            upload_font(
                supa,
                s,
                file,
                (scripts, kinds),
                fonts_state,
                Callback::new(move |_| load_fonts()),
            );
        },
    );
    let fonts_save = move |reset: bool, choices: Vec<wameedh_supa::fonts::FontChoice>| {
        fonts_state.set(FontsState::Applying);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                fonts_state.set(FontsState::ApplyFailed("D-503".into()));
                return;
            };
            let done = if reset {
                supa.reset_fonts(&s).await
            } else {
                supa.save_fonts(&s, &choices).await
            };
            match done {
                Ok(()) => {
                    fonts_state.set(FontsState::Applied);
                    load_fonts();
                }
                Err(code) => fonts_state.set(FontsState::ApplyFailed(code.as_str().into())),
            }
        });
    };
    let fonts_apply = Callback::new(move |choices| fonts_save(false, choices));
    let fonts_reset = Callback::new(move |_| fonts_save(true, Vec::new()));
    // Leaving Settings closes Fonts; leaving People closes Profile questions. (Opening one
    // from elsewhere, by Ctrl K, comes into its section and keeps it open.)
    Effect::new(move |prev: Option<&'static str>| {
        let now = pc_section.get();
        if prev.is_some_and(|p| p == "settings" && now != "settings") {
            fonts_open.set(false);
        }
        if prev.is_some_and(|p| p == "people" && now != "people") {
            pq_open.set(false);
            pq_editing.set(None);
        }
        now
    });
    // P0.39 Audit log: Ctrl K "Audit log", inside People, for the audit_log power.
    use crate::screens::audit::{AuditLog, AuditState};
    let audit_state = RwSignal::new(AuditState::Loading);
    let load_audit = move || {
        audit_state.set(AuditState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                audit_state.set(AuditState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.audit_entries(&s).await {
                Ok(list) => audit_state.set(AuditState::Ready(list)),
                Err(code) => audit_state.set(AuditState::Error(code.as_str().into())),
            }
        });
    };
    // P5.11 Don't want to appear in posts, from Media's ⋯ menu.
    use crate::screens::no_posts::{Finder, NoPostsNote, NoPostsScreen, NoPostsState};
    let np_state = RwSignal::new(NoPostsState::Loading);
    let np_note = RwSignal::new(None::<NoPostsNote>);
    let np_busy = RwSignal::new(false);
    let np_finder = Finder::new();
    let np_open = RwSignal::new(false);
    // Upload limits, opened from the same menu.
    let md_limits = RwSignal::new(false);
    // Tags to confirm, too; and Hidden chosen instead of the albums.
    let gn_open = RwSignal::new(false);
    let md_view = RwSignal::new(crate::screens::media::MediaView::Albums);
    let load_np = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                np_state.set(NoPostsState::Error("D-503".into()));
                return;
            };
            match supa.no_posts_list(&s).await {
                Ok(list) => np_state.set(NoPostsState::Ready(list)),
                Err(code) => np_state.set(NoPostsState::Error(code.as_str().into())),
            }
        });
    };
    // The searches: whom to add to the list, who is on a picture, who a guest meant.
    let tg_finder = Finder::new();
    let gn_finder = Finder::new();
    let ms = crate::screens::media_search::PictureSearch::new();
    let we_tickets = crate::screens::part_tickets::TicketsForm::new();
    let wt_finder = we_tickets.finder;
    for (n, finder) in [np_finder, tg_finder, gn_finder, ms.finder, wt_finder]
        .into_iter()
        .enumerate()
    {
        // It answers what was typed, a moment after the last key.
        Effect::new(move |_| {
            let words = finder.words.get();
            finder.none.set(false);
            // Searching pictures by person has its own power (R91).
            let allowed = n != 3 || account.powers.with(|p| p.sees("search_by_person"));
            if !allowed || words.trim().chars().count() < 3 {
                finder.found.set(Vec::new());
                return;
            }
            set_timeout(
                move || {
                    if finder.words.get_untracked() != words {
                        return;
                    }
                    leptos::task::spawn_local(async move {
                        let (Some(supa), Some(s)) =
                            (crate::session::supa(), account.session.get_untracked())
                        else {
                            return;
                        };
                        if let Ok(found) = supa.find_people(&s, &words).await
                            && finder.words.get_untracked() == words
                        {
                            finder.none.set(found.is_empty());
                            finder.found.set(found);
                        }
                    });
                },
                std::time::Duration::from_millis(250),
            );
        });
    }
    let np_save = Callback::new(
        move |(id, on, why): crate::screens::no_posts::NoPostsChange| {
            np_busy.set(true);
            np_note.set(None);
            let name = np_finder
                .found
                .get_untracked()
                .into_iter()
                .find(|p| p.id == id)
                .map(|p| p.name);
            leptos::task::spawn_local(async move {
                let (Some(supa), Some(s)) =
                    (crate::session::supa(), account.session.get_untracked())
                else {
                    np_note.set(Some(NoPostsNote::Failed("D-503".into())));
                    np_busy.set(false);
                    return;
                };
                match supa.set_no_posts(&s, &id, on, &why).await {
                    Ok(()) => {
                        np_note.set(name.filter(|_| on).map(NoPostsNote::Added));
                        if let Ok(list) = supa.no_posts_list(&s).await {
                            np_state.set(NoPostsState::Ready(list));
                        }
                    }
                    Err(code) => np_note.set(Some(NoPostsNote::Failed(code.as_str().into()))),
                }
                np_busy.set(false);
            });
        },
    );
    let np_opens_pages = Signal::derive(move || account.powers.with(|p| p.sees("people")));
    let np_open_page = Callback::new(move |id: String| {
        if pc.get_untracked() {
            pc_section.set("people");
        } else {
            phone_tool.set(Some(Tool::People));
        }
        open_person.run(id);
    });
    let np_screen = move |phone: bool| {
        view! {
            <NoPostsScreen state=np_state note=np_note finder=np_finder phone=phone
                opens_pages=np_opens_pages.get_untracked() busy=np_busy on_save=np_save
                on_open_page=np_open_page
                on_retry=Callback::new(move |_| { np_state.set(NoPostsState::Loading); load_np() })
                on_back=Callback::new(move |_| np_open.set(false)) />
        }
    };
    // P5.14 Upload limits, from Settings, Media and from Media's ⋯ menu.
    use crate::screens::upload_limits::{LimitsNote, LimitsState, UploadLimitsScreen};
    let ul_open = RwSignal::new(false);
    let ul_state = RwSignal::new(LimitsState::Loading);
    let ul_space = RwSignal::new(None::<wameedh_supa::limits::DriveSpace>);
    let ul_note = RwSignal::new(None::<LimitsNote>);
    let ul_busy = RwSignal::new(false);
    let load_ul = move || {
        ul_state.set(LimitsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                ul_state.set(LimitsState::Error("D-503".into()));
                return;
            };
            match supa.upload_limits(&s).await {
                Ok(l) => ul_state.set(LimitsState::Ready(l)),
                Err(code) => ul_state.set(LimitsState::Error(code.as_str().into())),
            }
            // The limits work without it: the line just isn't there.
            if let Ok(d) = supa.drive_space(&s).await {
                ul_space.set(Some(d));
            }
        });
    };
    // Leaving Settings closes it, as it does Fonts.
    Effect::new(move |prev: Option<&'static str>| {
        let now = pc_section.get();
        if prev.is_some_and(|p| p == "settings" && now != "settings") {
            ul_open.set(false);
        }
        now
    });
    let ul_save = Callback::new(move |l: wameedh_supa::limits::UploadLimits| {
        ul_busy.set(true);
        ul_note.set(None);
        leptos::task::spawn_local(async move {
            let done = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.save_upload_limits(&s, &l).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            ul_note.set(Some(match done {
                Ok(()) => LimitsNote::Saved,
                Err(code) => LimitsNote::Failed(code.as_str().into()),
            }));
            ul_busy.set(false);
        });
    });
    let open_md_limits = Callback::new(move |_: ()| {
        ul_note.set(None);
        md_limits.set(true);
        load_ul();
    });
    let ul_screen = move |phone: bool, from_media: bool| {
        let edits = account
            .powers
            .with_untracked(|p| p.get("media_settings").edit);
        view! {
            <UploadLimitsScreen state=ul_state space=ul_space note=ul_note busy=ul_busy can_edit=edits phone=phone from_media=from_media
                on_save=ul_save on_retry=Callback::new(move |_| load_ul())
                on_back=Callback::new(move |_| if from_media { md_limits.set(false) } else { ul_open.set(false) }) />
        }
    };
    // P5.01 Media: the albums, then the one opened. What was opened last stays on the device,
    // per account, for when there is no connection.
    use crate::screens::media::{
        AlbumScreen, AlbumState, AllPictures, AllState, MediaHomeScreen, MediaState, MediaTools,
        MediaView, Thumbs, album_names,
    };
    let md_state = RwSignal::new(MediaState::Loading);
    let md_album = RwSignal::new(AlbumState::Loading);
    let md_session = RwSignal::new(None::<String>);
    let md_filter = crate::screens::media_filter::Filter::new();
    let rv_filter = crate::screens::media_filter::Filter::new();
    let al_state = RwSignal::new(AllState::Loading);
    let al_filter = crate::screens::media_filter::Filter::new();
    // The open album, as the list knows it.
    let md_open = RwSignal::new(None::<wameedh_supa::media::AlbumCard>);
    let md_no_posts = Signal::derive(move || {
        np_state.with(|s| match s {
            NoPostsState::Ready(list) => Some(list.len() as u32),
            _ => None,
        })
    });
    let md_asked = StoredValue::new(std::collections::HashSet::<String>::new());
    let md_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let md_thumbs = Thumbs {
        urls: md_urls,
        want: Callback::new(move |id: String| {
            // The strip and the album show the same picture: it is asked for once.
            if !md_asked
                .try_update_value(|a| a.insert(id.clone()))
                .unwrap_or(false)
            {
                return;
            }
            leptos::task::spawn_local(async move {
                let got = match (crate::session::supa(), account.session.get_untracked()) {
                    (Some(supa), Some(s)) => supa.media_thumb(&s, &id).await.ok(),
                    _ => None,
                };
                let url = got.and_then(|b| crate::screens::public_profile::bytes_url(&b));
                match url {
                    Some(u) => md_urls.update(|m| {
                        m.insert(id, u);
                    }),
                    // Asked again the next time it comes into view.
                    None => md_asked.update_value(|a| {
                        a.remove(&id);
                    }),
                }
            });
        }),
    };
    // Another account on this device starts with none of the last one's pictures.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            for u in md_urls.get_untracked().values() {
                let _ = web_sys::Url::revoke_object_url(u);
            }
            md_urls.set(Default::default());
            md_asked.set_value(Default::default());
            md_open.set(None);
            al_state.set(AllState::Loading);
            al_filter.clear();
            ms.clear();
            ms.places.set(None);
            md_state.set(MediaState::Loading);
            np_state.set(NoPostsState::Loading);
        }
        who
    });
    let load_album = move |id: String| {
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.album.{}.{id}", s.user.id);
            let store = window().local_storage().ok().flatten();
            let got = match crate::session::supa() {
                Some(supa) => supa.media_album(&s, &id).await,
                None => Err(ErrorCode::D503),
            };
            // Stale: another album was opened while this one loaded.
            if md_open.with_untracked(|o| o.as_ref().is_none_or(|o| o.id != id)) {
                return;
            }
            md_album.set(match got {
                Ok(a) => {
                    if let (Some(st), Ok(j)) = (store, serde_json::to_string(&a)) {
                        let _ = st.set_item(&key, &j);
                    }
                    AlbumState::Ready(a)
                }
                Err(code) => store
                    .filter(|_| code == ErrorCode::D503)
                    .and_then(|st| st.get_item(&key).ok().flatten())
                    .and_then(|j| serde_json::from_str(&j).ok())
                    .map(AlbumState::Ready)
                    .unwrap_or_else(|| AlbumState::Error(code.as_str().into())),
            });
        });
    };
    // P5.16 All. What is already shown stays while it is read again.
    let load_al = move || {
        leptos::task::spawn_local(async move {
            let who = |s: &wameedh_supa::auth::Session| s.user.id.clone();
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let got = match crate::session::supa() {
                Some(supa) => supa.media_all(&s).await,
                None => Err(wameedh_core::ErrorCode::D503),
            };
            if account
                .session
                .with_untracked(|now| now.as_ref().map(who) != Some(who(&s)))
            {
                return;
            }
            match got {
                Ok(v) => al_state.set(AllState::Ready(v)),
                Err(_) if al_state.with_untracked(|a| matches!(a, AllState::Ready(_))) => {}
                Err(code) => al_state.set(AllState::Error(code.as_str().into())),
            }
        });
    };
    Effect::new(move |was: Option<MediaView>| {
        let now = md_view.get();
        if now == MediaView::All && was != Some(now) {
            if al_state.with_untracked(|a| matches!(a, AllState::Error(_))) {
                al_state.set(AllState::Loading);
            }
            load_al();
        }
        now
    });
    // The album open, and All, after something in them changed.
    let load_walls = move || {
        if let Some(c) = md_open.get_untracked() {
            load_album(c.id);
        }
        if md_view.get_untracked() == MediaView::All {
            load_al();
        }
    };
    let md_pick = Callback::new(move |c: wameedh_supa::media::AlbumCard| {
        let id = c.id.clone();
        if md_open.with_untracked(|o| o.as_ref().is_none_or(|o| o.id != id)) {
            md_album.set(AlbumState::Loading);
            md_session.set(None);
            md_filter.clear();
        }
        md_open.set(Some(c));
        load_album(id);
    });
    let load_md = move || {
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.media.{}", s.user.id);
            let store = window().local_storage().ok().flatten();
            let got = match crate::session::supa() {
                Some(supa) => supa.media_home(&s).await,
                None => Err(ErrorCode::D503),
            };
            let st = match got {
                Ok(h) => {
                    if let (Some(st), Ok(j)) = (store, serde_json::to_string(&h)) {
                        let _ = st.set_item(&key, &j);
                    }
                    MediaState::Ready(h)
                }
                Err(code) => store
                    .filter(|_| code == ErrorCode::D503)
                    .and_then(|st| st.get_item(&key).ok().flatten())
                    .and_then(|j| serde_json::from_str(&j).ok())
                    .map(MediaState::Ready)
                    .unwrap_or_else(|| MediaState::Error(code.as_str().into())),
            };
            // PC shows an album beside the list from the start.
            if let MediaState::Ready(h) = &st
                && pc.get_untracked()
                && md_open.with_untracked(Option::is_none)
                && let Some(first) = h.albums.first()
            {
                md_pick.run(first.clone());
            }
            md_state.set(st);
        });
    };
    // P5.13 Search: what it can be about comes with the first letter typed.
    use crate::screens::media_search::{FoundState, PictureResults, SearchPage};
    Effect::new(move |_| {
        let typing = ms.finder.words.with(|w| !w.trim().is_empty());
        if !typing || ms.places.with_untracked(Option::is_some) {
            return;
        }
        leptos::task::spawn_local(async move {
            if let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            {
                // Without them there is nothing to offer; the next letter asks again.
                if let Ok(p) = supa.media_places(&s).await {
                    ms.places.set(Some(p));
                }
            }
        });
    });
    let load_ms = move || {
        let (terms, any) = (ms.terms.get_untracked(), ms.any.get_untracked());
        if terms.is_empty() {
            return;
        }
        ms.found.set(FoundState::Loading);
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let asked: Vec<_> = terms.iter().map(|t| (t.kind, t.id.clone())).collect();
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.media_search(&s, &asked, !any).await,
                _ => Err(ErrorCode::D503),
            };
            // Stale: another term was chosen while it looked.
            if ms.terms.with_untracked(|t| *t != terms) || ms.any.get_untracked() != any {
                return;
            }
            ms.found.set(match got {
                Ok(v) => FoundState::Ready(v),
                Err(code) => FoundState::Error(code.as_str().into()),
            });
        });
    };
    Effect::new(move |_| {
        ms.terms.track();
        ms.any.track();
        load_ms();
    });
    // P5.02 Upload, for whoever edits pictures; it goes on when its page is closed.
    use crate::screens::upload_media::{FormState, Step, UploadMedia, Uploads};
    let mu = Uploads::new();
    let mu_open = RwSignal::new(false);
    let load_mu = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                mu.form.set(FormState::Error("D-503".into()));
                return;
            };
            match supa.media_upload_form(&s).await {
                Ok(f) => {
                    if mu.photographer.with_untracked(String::is_empty) {
                        mu.photographer.set(s.user.id.clone());
                    }
                    mu.form.set(FormState::Ready(f));
                }
                Err(code) => mu.form.set(FormState::Error(code.as_str().into())),
            }
        });
    };
    let open_mu = Callback::new(move |_: ()| {
        mu_open.set(true);
        // An upload on its way, or just done, is shown as it is.
        if mu.step.get_untracked() != Step::Sending {
            mu.form.set(FormState::Loading);
            load_mu();
        }
    });
    let mu_send = Callback::new(move |_: ()| {
        mu.send(
            account,
            Callback::new(move |_| {
                load_md();
                load_walls();
            }),
        )
    });
    // Another account: nothing of the last one's goes on.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            mu.stop();
            mu.again();
            mu.photographer.set(String::new());
            mu.album.set(String::new());
            mu_open.set(false);
        }
        who
    });
    // P5.03 Review, for whoever edits pictures.
    use crate::screens::review::{ReviewScreen, ReviewState, Reviews};
    let rv = Reviews::new();
    // The album and session under review; no album is the newest that waits.
    let rv_open = RwSignal::new(None::<(Option<String>, Option<String>)>);
    let rv_asked = StoredValue::new(Vec::<String>::new());
    let rv_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let rv_large = Thumbs {
        urls: rv_urls,
        want: Callback::new(move |id: String| {
            if rv_asked.with_value(|a| a.contains(&id)) {
                return;
            }
            rv_asked.update_value(|a| a.push(id.clone()));
            // The last dozen are kept: an album of large pictures would fill a phone's memory.
            let old = rv_asked
                .try_update_value(|a| (a.len() > 12).then(|| a.remove(0)))
                .flatten();
            if let Some(url) = old.and_then(|o| rv_urls.try_update(|m| m.remove(&o)).flatten()) {
                let _ = web_sys::Url::revoke_object_url(&url);
            }
            leptos::task::spawn_local(async move {
                let got = match (crate::session::supa(), account.session.get_untracked()) {
                    (Some(supa), Some(s)) => supa.media_large(&s, &id).await.ok(),
                    _ => None,
                };
                match got.and_then(|b| crate::screens::public_profile::bytes_url(&b)) {
                    Some(u) if rv_asked.with_value(|a| a.contains(&id)) => rv_urls.update(|m| {
                        m.insert(id, u);
                    }),
                    Some(u) => {
                        let _ = web_sys::Url::revoke_object_url(&u);
                    }
                    None => rv_asked.update_value(|a| a.retain(|x| *x != id)),
                }
            });
        }),
    };
    use crate::screens::picture::{PictureScreen, PictureState, Pictures, Said, write};
    use crate::screens::review::Mark;
    use crate::screens::video::Originals;
    let originals = Originals {
        url: Callback::new(
            move |(id, done): (String, Callback<Result<String, wameedh_core::ErrorCode>>)| {
                leptos::task::spawn_local(async move {
                    done.run(
                        match (crate::session::supa(), account.session.get_untracked()) {
                            (Some(supa), Some(s)) => supa.media_original(&s, &id).await,
                            _ => Err(wameedh_core::ErrorCode::D503),
                        },
                    );
                });
            },
        ),
    };
    // P5.04 Picture: the one open, and those already looked at, so going back is instant.
    let pi = Pictures::new();
    let pi_kept = StoredValue::new(std::collections::HashMap::<
        String,
        wameedh_supa::media::Picture,
    >::new());
    let pi_last = RwSignal::new(None::<String>);
    let fetch_pi = move |id: String| {
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let who = account.session.get_untracked();
            let got = match (crate::session::supa(), &who) {
                (Some(supa), Some(s)) => supa.media_item(s, &id).await,
                _ => Err(ErrorCode::D503),
            };
            // Another account since: nothing of the first one is kept.
            let user =
                |s: &Option<wameedh_supa::auth::Session>| s.as_ref().map(|s| s.user.id.clone());
            if user(&who) != user(&account.session.get_untracked()) {
                return;
            }
            let mine = pi.open.with_untracked(|o| o.as_ref() == Some(&id));
            match got {
                Ok(mut p) => {
                    // What the server doesn't have yet is laid over it.
                    rv.queue
                        .with_untracked(|q| q.iter().for_each(|m| write(&mut p, m)));
                    pi_kept.update_value(|k| {
                        k.insert(id.clone(), p.clone());
                    });
                    // Review shows the same people.
                    let old = rv.state.with_untracked(|s| match s {
                        ReviewState::Ready(Some(r)) => r
                            .items
                            .iter()
                            .position(|i| i.id == id && i.people != p.item.people),
                        _ => None,
                    });
                    if let Some(at) = old {
                        rv.state.update(|s| {
                            if let ReviewState::Ready(Some(r)) = s {
                                r.items[at].people = p.item.people.clone();
                            }
                        });
                    }
                    if mine {
                        pi.state.set(PictureState::Ready(Box::new(p)));
                    }
                }
                Err(code) => {
                    let shown = pi_kept.with_value(|k| k.contains_key(&id));
                    // A connection lost while it shows leaves it there.
                    if mine && !(shown && code == ErrorCode::D503) {
                        pi_kept.update_value(|k| {
                            k.remove(&id);
                        });
                        pi.state.set(PictureState::Error(code.as_str().into()));
                    }
                }
            }
        });
    };
    let show_pi = Callback::new(move |id: String| {
        pi.said.set(None);
        pi.typed.set(String::new());
        pi.state
            .set(match pi_kept.with_value(|k| k.get(&id).cloned()) {
                Some(p) => PictureState::Ready(Box::new(p)),
                None => PictureState::Loading,
            });
        pi.open.set(Some(id.clone()));
        let next = pi.around.with_untracked(|v| {
            let at = v.iter().position(|i| *i == id)?;
            v.get(at + 1).cloned()
        });
        fetch_pi(id);
        if let Some(n) = next.filter(|n| pi_kept.with_value(|k| !k.contains_key(n))) {
            fetch_pi(n.clone());
            rv_large.want.run(n);
        }
    });
    let pi_change = Callback::new(move |change: serde_json::Value| {
        use wameedh_core::error::ErrorCode;
        let Some(id) = pi.open.get_untracked() else {
            return;
        };
        let before = pi.state.get_untracked();
        let m = Mark {
            items: vec![id.clone()],
            change,
        };
        let keep = move |s: PictureState| {
            if let PictureState::Ready(p) = s {
                pi_kept.update_value(|k| {
                    k.insert(p.item.id.clone(), *p);
                });
            }
        };
        pi.said.set(None);
        pi.write(&m);
        keep(pi.state.get_untracked());
        // After one that waits, the rest wait behind it, so the last one stays the last.
        if rv.queue.with_untracked(|q| !q.is_empty()) {
            rv.mark(m);
            rv.send(account);
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.media_mark(&s, &m.items, &m.change).await,
                _ => Err(ErrorCode::D503),
            };
            let mine = pi.open.with_untracked(|o| o.as_ref() == Some(&id));
            match got {
                Ok(()) => {
                    if let Some(w) = m.change.get("shared_with").and_then(|w| w.as_str())
                        && mine
                    {
                        pi.said.set(Some(Said::Seen(w.into())));
                    }
                    if m.change.get("say").is_some() {
                        fetch_pi(id);
                    }
                }
                Err(ErrorCode::D503) => {
                    rv.mark(m);
                    rv.send(account);
                }
                Err(code) => {
                    keep(before.clone());
                    if mine {
                        pi.state.set(before);
                        pi.said.set(Some(Said::NotSaved(code.as_str().into())));
                        if let Some(text) = m.change.get("say").and_then(|t| t.as_str())
                            && pi.typed.with_untracked(String::is_empty)
                        {
                            pi.typed.set(text.into());
                        }
                    }
                }
            }
        });
    });
    let close_pi = Callback::new(move |_: ()| {
        pi_last.set(pi.open.get_untracked());
        pi.open.set(None);
        load_md();
        load_walls();
    });
    // P5.06 Tag people, on the picture page and in Review.
    use crate::screens::tagging::{Tag, TagAnswer, Tagging};
    let tagging = Tagging {
        save: Callback::new(move |(id, tag, done): (String, Tag, TagAnswer)| {
            leptos::task::spawn_local(async move {
                let got = match (
                    crate::session::supa(),
                    account.session.get_untracked(),
                    &tag,
                ) {
                    (Some(supa), _, Tag::Name(typed)) => supa.tag_name(&id, typed).await,
                    (Some(supa), Some(s), Tag::Add(p)) => supa.tag_person(&s, &id, &p.id).await,
                    (Some(supa), Some(s), Tag::Remove(p)) => supa.untag_person(&s, &id, p).await,
                    _ => Err(wameedh_core::ErrorCode::D503),
                };
                if got.is_ok() && account.powers.with_untracked(|p| p.sees("pictures")) {
                    fetch_pi(id);
                }
                done.run(got);
            });
        }),
        finder: tg_finder,
        guest: Signal::derive(move || account.session.with(Option::is_none)),
    };
    let pi_screen = move |phone: bool| {
        view! {
            <PictureScreen pictures=pi phone=phone offline=offline
                waiting=Signal::derive(move || rv.queue.with(|q| !q.is_empty()))
                thumbs=md_thumbs large=rv_large originals=originals tagging=tagging on_change=pi_change on_go=show_pi
                on_retry=Callback::new(move |_| if let Some(id) = pi.open.get_untracked() { show_pi.run(id) })
                on_back=close_pi />
        }
    };
    let load_rv = move || {
        let Some((album, of)) = rv_open.get_untracked() else {
            return;
        };
        rv.state.set(ReviewState::Loading);
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => {
                    supa.media_review(&s, album.as_deref(), of.as_deref()).await
                }
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            // Stale: left, or another one opened, while it loaded.
            if rv_open.with_untracked(|o| *o != Some((album, of))) {
                return;
            }
            match got {
                Ok(r) => rv.show(r),
                Err(code) => rv.state.set(ReviewState::Error(code.as_str().into())),
            }
        });
    };
    let open_rv = move |album: Option<String>, of: Option<String>| {
        rv_open.set(Some((album, of)));
        rv_filter.clear();
        load_rv();
    };
    // Each account's own marks: what waited when the app was closed is sent now.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.as_ref() != Some(&who) {
            rv_open.set(None);
            pi.open.set(None);
            pi_kept.set_value(Default::default());
            for u in rv_urls.get_untracked().values() {
                let _ = web_sys::Url::revoke_object_url(u);
            }
            rv_urls.set(Default::default());
            rv_asked.set_value(Vec::new());
            rv.state.set(ReviewState::Loading);
            rv.restore(who.as_deref().unwrap_or_default());
            rv.send(account);
        }
        who
    });
    let mu_screen = move |phone: bool| {
        view! {
            <UploadMedia uploads=mu phone=phone offline=offline today=wh_today.iso() on_send=mu_send
                on_retry=Callback::new(move |_| { mu.form.set(FormState::Loading); load_mu() })
                on_back=Callback::new(move |_| {
                    mu_open.set(false);
                    if mu.step.get_untracked() == Step::Sending && !mu.going() { mu.again() }
                })
                on_review=Some(Callback::new(move |_| {
                    let of = mu.session.get_untracked();
                    mu_open.set(false);
                    open_rv(Some(mu.album.get_untracked()), Some(of).filter(|s| s.len() == 36));
                    mu.again();
                })) />
        }
    };
    let rv_screen = move |phone: bool| {
        view! {
            <ReviewScreen reviews=rv phone=phone offline=offline thumbs=md_thumbs large=rv_large originals=originals tagging=tagging filter=rv_filter
                on_mark=Callback::new(move |_| rv.send(account))
                on_retry=Callback::new(move |_| load_rv())
                on_leave=Callback::new(move |album: Option<String>| {
                    rv_open.set(None);
                    let card = album.and_then(|id| md_state.with_untracked(|s| match s {
                        MediaState::Ready(h) => h.albums.iter().find(|a| a.id == id).cloned(),
                        _ => None,
                    }));
                    load_md();
                    match card {
                        Some(c) => md_pick.run(c),
                        None => load_walls(),
                    }
                }) />
        }
    };
    let reviews_too = move || account.powers.with(|p| p.get("pictures").edit);
    // P5.05 Hidden, and P5.09 the names guests typed.
    use crate::screens::guest_names::{GuestNames, NamesNote, NamesState};
    use crate::screens::media::{HiddenPictures, HiddenState};
    let hd_state = RwSignal::new(HiddenState::Loading);
    let hd_picked = RwSignal::new(Vec::<String>::new());
    let hd_busy = RwSignal::new(false);
    let hd_failed = RwSignal::new(None::<String>);
    let load_hd = move || {
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.media_hidden(&s).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            hd_state.set(match got {
                Ok(g) => HiddenState::Ready(g),
                Err(code) => HiddenState::Error(code.as_str().into()),
            });
        });
    };
    Effect::new(move |was: Option<bool>| {
        let on = md_view.get() == MediaView::Hidden;
        if on && was != Some(true) {
            hd_picked.set(Vec::new());
            hd_failed.set(None);
            hd_state.set(HiddenState::Loading);
            load_hd();
        }
        on
    });
    let hd_show = Callback::new(move |items: Vec<String>| {
        hd_busy.set(true);
        hd_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => {
                    let change = serde_json::json!({ "hidden": false });
                    supa.media_mark(&s, &items, &change).await
                }
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            hd_busy.set(false);
            match got {
                Ok(()) => {
                    hd_picked.set(Vec::new());
                    pi_kept.update_value(|k| k.retain(|id, _| !items.contains(id)));
                    load_hd();
                    load_md();
                    load_walls();
                }
                Err(code) => hd_failed.set(Some(code.as_str().into())),
            }
        });
    });
    let hd_screen = move |phone: bool| {
        view! {
            <HiddenPictures state=hd_state phone=phone edits=Signal::derive(reviews_too) picked=hd_picked busy=hd_busy
                failed=hd_failed thumbs=md_thumbs on_show=hd_show
                on_retry=Callback::new(move |_| { hd_state.set(HiddenState::Loading); load_hd() }) />
        }
    };
    let gn_state = RwSignal::new(NamesState::Loading);
    let gn_note = RwSignal::new(None::<NamesNote>);
    let gn_busy = RwSignal::new(None::<String>);
    let load_gn = move || {
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.media_names(&s).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            gn_state.set(match got {
                Ok(l) => NamesState::Ready(l),
                Err(code) => NamesState::Error(code.as_str().into()),
            });
        });
    };
    let open_gn = Callback::new(move |_: ()| {
        gn_note.set(None);
        gn_state.set(NamesState::Loading);
        gn_open.set(true);
        load_gn();
    });
    let gn_settle = Callback::new(
        move |(id, who): (String, Option<wameedh_supa::people::FoundPerson>)| {
            if gn_busy.with_untracked(Option::is_some) {
                return;
            }
            gn_busy.set(Some(id.clone()));
            gn_note.set(None);
            leptos::task::spawn_local(async move {
                let got = match (crate::session::supa(), account.session.get_untracked()) {
                    (Some(supa), Some(s)) => {
                        let person = who.as_ref().map(|p| p.id.as_str());
                        supa.settle_name(&s, &id, person).await
                    }
                    _ => Err(wameedh_core::ErrorCode::D503),
                };
                gn_busy.set(None);
                match got {
                    Ok(()) => {
                        gn_state.update(|s| {
                            if let NamesState::Ready(l) = s
                                && let Some(at) = l.iter().position(|g| g.id == id)
                            {
                                let g = l.remove(at);
                                pi_kept.update_value(|k| {
                                    k.remove(&g.item);
                                });
                            }
                        });
                        gn_note.set(who.map(|p| NamesNote::On(p.name)));
                        load_md();
                    }
                    Err(code) => gn_note.set(Some(NamesNote::Failed(code.as_str().into()))),
                }
            });
        },
    );
    let gn_screen = move |phone: bool| {
        view! {
            <GuestNames state=gn_state note=gn_note finder=gn_finder phone=phone thumbs=md_thumbs busy=gn_busy
                on_settle=gn_settle on_retry=Callback::new(move |_| { gn_state.set(NamesState::Loading); load_gn() })
                on_back=Callback::new(move |_| gn_open.set(false)) />
        }
    };
    // P5.10 Export: goes on when its dialog is closed, on any screen.
    use crate::screens::media_export::{ExportOf, Exporting, MediaExport};
    let ex = Exporting::new();
    let ex_start = Callback::new(move |_: ()| {
        crate::screens::media_export::start(
            ex,
            ui.lang.get_untracked(),
            Signal::derive(move || account.session.get()),
        );
    });
    let md_tools = move || MediaTools {
        search: Some(ms),
        filter: Some(md_filter),
        hidden: account.powers.with(|p| p.sees("pictures")).then(|| {
            Callback::new(move |_| {
                ms.clear();
                md_view.set(MediaView::Hidden)
            })
        }),
        all: account.powers.with(|p| p.sees("pictures")).then(|| {
            Callback::new(move |_| {
                ms.clear();
                md_view.set(MediaView::All)
            })
        }),
        tags: reviews_too().then(|| {
            let n = md_state.with(|s| match s {
                MediaState::Ready(h) => h.tags,
                _ => 0,
            });
            (n, open_gn)
        }),
        review: reviews_too().then(|| Callback::new(move |_| open_rv(None, None))),
        upload: account
            .powers
            .with(|p| p.get("pictures").edit)
            .then_some(open_mu),
        limits: account
            .powers
            .with(|p| p.sees("media_settings"))
            .then(|| Callback::new(move |_| open_md_limits.run(()))),
        ..Default::default()
    };
    // P5.17: deleted pictures leave every wall at once; the server deletes them when Undo is
    // over.
    use crate::screens::deleting::{DeletedPictures, Deleting};
    use crate::screens::workshop_management::DeleteStep;
    let dl_removed = RwSignal::new(std::collections::HashSet::<String>::new());
    let dl_note = RwSignal::new(None::<DeletedPictures>);
    let dl_for_good = move |ids: Vec<String>| {
        use wameedh_core::ErrorCode;
        leptos::task::spawn_local(async move {
            let (gone, why) = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.media_delete(&s, &ids).await,
                _ => (Vec::new(), Some(ErrorCode::D503)),
            };
            let kept: Vec<String> = ids.into_iter().filter(|i| !gone.contains(i)).collect();
            if !kept.is_empty() {
                dl_removed.update(|r| r.retain(|i| !kept.contains(i)));
                dl_note.set(Some(DeletedPictures {
                    ids: kept,
                    step: DeleteStep::Failed(why.unwrap_or(ErrorCode::D500)),
                }));
            }
            load_md();
            load_walls();
            if md_view.get_untracked() == MediaView::Hidden {
                load_hd();
            }
        });
    };
    provide_context(Deleting {
        removed: dl_removed,
        note: dl_note,
        go: Callback::new(move |ids: Vec<String>| {
            // Some more before the last ones' Undo is over: those go now.
            if let Some(before) = dl_note.get_untracked()
                && before.step == DeleteStep::Undo
            {
                dl_for_good(before.ids);
            }
            // The wall opens where the picture was: on the one after it.
            if let [one] = ids.as_slice()
                && pi_last.with_untracked(|l| l.as_ref() == Some(one))
            {
                pi_last.set(pi.around.with_untracked(|v| {
                    let at = v.iter().position(|i| i == one)?;
                    v.get(at + 1).or(v.get(at.checked_sub(1)?)).cloned()
                }));
            }
            dl_removed.update(|r| r.extend(ids.iter().cloned()));
            let d = DeletedPictures {
                ids,
                step: DeleteStep::Undo,
            };
            dl_note.set(Some(d.clone()));
            set_timeout(
                move || {
                    if dl_note.get_untracked().as_ref() == Some(&d) {
                        dl_note.set(None);
                        dl_for_good(d.ids);
                    }
                },
                crate::session::UNDO_FOR,
            );
        }),
        undo: Callback::new(move |_| {
            if let Some(d) = dl_note.get_untracked() {
                dl_removed.update(|r| r.retain(|i| !d.ids.contains(i)));
            }
            dl_note.set(None);
        }),
    });
    let al_screen = move |phone: bool| {
        view! {
            <AllPictures state=al_state phone=phone filter=al_filter
                albums=Signal::derive(move || md_state.with(album_names)) thumbs=md_thumbs
                on_open=Callback::new(move |(id, all)| {
                    pi.around.set(all);
                    show_pi.run(id);
                })
                last=pi_last.try_update_untracked(Option::take).flatten()
                edits=Signal::derive(reviews_too)
                on_retry=Callback::new(move |_| { al_state.set(AllState::Loading); load_al() }) />
        }
    };
    let md_home = move |phone: bool| {
        view! {
            <MediaHomeScreen state=md_state phone=phone offline=offline tools=md_tools()
                open=Signal::derive(move || md_open.with(|o| o.as_ref().map(|o| o.id.clone())).filter(|_| md_view.get() == MediaView::Albums))
                thumbs=md_thumbs no_posts=md_no_posts view=md_view all_view=ViewFn::from(move || al_screen(true)) hidden_view=ViewFn::from(move || hd_screen(true))
                today=wh_today.iso() on_album=Callback::new(move |c| { md_view.set(MediaView::Albums); ms.clear(); md_pick.run(c) })
                on_no_posts=Callback::new(move |_| { np_note.set(None); np_open.set(true) })
                on_retry=Callback::new(move |_| { md_state.set(MediaState::Loading); load_md() })
                inbox=0u32 on_inbox=Callback::new(|_| ()) />
        }
    };
    let md_one = move |phone: bool| {
        view! {
            <AlbumScreen state=md_album known=md_open phone=phone offline=offline
                tools=MediaTools {
                    review: reviews_too().then(|| Callback::new(move |of| {
                        open_rv(md_open.with_untracked(|o| o.as_ref().map(|o| o.id.clone())), of)
                    })),
                    export: Some(Callback::new(move |_| md_album.with_untracked(|s| {
                        if let AlbumState::Ready(a) = s {
                            let c = &a.card;
                            ex.show(ExportOf {
                                id: c.id.clone(),
                                name: c.name.clone(),
                                what: crate::screens::media::what_in(ui.lang.get_untracked(), c.pictures, c.videos, c.sessions),
                                size: a.items.iter().filter_map(|i| i.size).sum(),
                            });
                        }
                    }))),
                    ..md_tools()
                } thumbs=md_thumbs today=wh_today.iso()
                on_retry=Callback::new(move |_| {
                    if let Some(c) = md_open.get_untracked() {
                        md_album.set(AlbumState::Loading);
                        load_album(c.id);
                    }
                })
                on_open=Some(Callback::new(move |(id, all)| {
                    pi.around.set(all);
                    show_pi.run(id);
                })) session=Some(md_session)
                last=pi_last.try_update_untracked(Option::take).flatten()
                on_back=Callback::new(move |_| md_open.set(None)) />
        }
    };
    let ms_open = Callback::new(move |(id, all): (String, Vec<String>)| {
        pi.around.set(all);
        show_pi.run(id);
    });
    let ms_retry = Callback::new(move |_| load_ms());
    let md_phone_open = Memo::new(move |_| {
        phone_tool.get() == Some(Tool::Media)
            && !np_open.get()
            && !md_limits.get()
            && !gn_open.get()
            && (md_open.with(Option::is_some) || ms.open.get())
    });
    // P1.22 Workshop management and P1.11 New workshop, for the workshops power.
    use crate::screens::workshop_management::{
        NewState, NewWorkshopSheet, WmState, WorkshopManagement,
    };
    let wm_state = RwSignal::new(WmState::Loading);
    let wm_archive = RwSignal::new(false);
    let wm_archived = RwSignal::new(None::<crate::screens::workshop_management::Archived>);
    let nw_open = RwSignal::new(false);
    let nw_state = RwSignal::new(NewState::Typing);
    let nw_name = RwSignal::new(String::new());
    let load_wm = move || {
        wm_state.set(WmState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                wm_state.set(WmState::Error("D-503".into()));
                return;
            };
            match supa.workshop_management(&s).await {
                Ok(m) => wm_state.set(WmState::Ready(m)),
                Err(code) => wm_state.set(WmState::Error(code.as_str().into())),
            }
        });
    };
    // Archive, Bring back, or Undo of either: said at the top once the list is read again.
    let archive_workshop = Callback::new(move |(id, name, archived): (String, String, bool)| {
        wm_archived.set(None);
        leptos::task::spawn_local(async move {
            let (supa, s) = (crate::session::supa(), account.session.get_untracked());
            let mut got = Err(wameedh_core::ErrorCode::D503);
            if let (Some(supa), Some(s)) = (supa, s) {
                got = supa.archive_workshop(&s, &id, archived).await;
                if got.is_ok()
                    && let Ok(m) = supa.workshop_management(&s).await
                {
                    wm_state.set(WmState::Ready(m));
                }
            }
            wm_archived.set(Some(crate::screens::workshop_management::Archived {
                id,
                name,
                archived,
                failed: got.err(),
            }));
        });
    });
    // P1.12 Workshop editor and P1.13 Basics: a draft opened from the list.
    use crate::screens::workshop_editor::{
        AudienceForm, BasicsForm, BasicsState, WeState, WorkshopEditor,
    };
    let we_open = RwSignal::new(None::<(String, String)>);
    let we_state = RwSignal::new(WeState::Loading);
    let we_part = RwSignal::new(None::<&'static str>);
    let basics = BasicsForm::new();
    let audience = AudienceForm::new();
    let sessions = crate::screens::sessions::SessionsForm::new();
    let seats = crate::screens::seats::SeatsForm::new();
    let form = crate::screens::form_builder::FormBuilder::new();
    let publish = crate::screens::publish::PublishForm::new();
    use crate::screens::workshop_management::DeletedDraft;
    let deleted_draft = RwSignal::new(None::<DeletedDraft>);
    // Who can fill the missing parts and who was asked; a failure just shows no tickets.
    // The draft its tickets are sent from in Workshop management, without opening it.
    let tickets_of = RwSignal::new(None::<String>);
    let tickets_for = move |id: &str| {
        we_open
            .with_untracked(|o| o.as_ref().map(|o| o.0.clone()))
            .or_else(|| tickets_of.get_untracked())
            .as_deref()
            == Some(id)
    };
    let load_part_tickets = move |id: String| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                return;
            };
            let got = supa.workshop_tickets(&s, &id).await;
            if !tickets_for(&id) {
                return;
            }
            match got {
                Ok(list) => we_tickets.parts.set(list),
                Err(code) if we_tickets.open.get_untracked() => {
                    we_tickets.failed.set(Some(code.as_str().into()))
                }
                Err(_) => {}
            }
        });
    };
    let send_tickets = Callback::new(move |list: crate::screens::part_tickets::Tickets| {
        let Some(id) = we_open
            .get_untracked()
            .map(|o| o.0)
            .or_else(|| tickets_of.get_untracked())
        else {
            return;
        };
        we_tickets.busy.set(true);
        we_tickets.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.send_workshop_tickets(&s, &id, &list).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            we_tickets.busy.set(false);
            if !tickets_for(&id) {
                return;
            }
            match got {
                Ok(list) => {
                    we_tickets.parts.set(list);
                    we_tickets.sent();
                }
                Err(code) => we_tickets.failed.set(Some(code.as_str().into())),
            }
        });
    });
    // Read again whenever the draft is: a part just filled closes its ticket.
    Effect::new(move |_| {
        if let WeState::Ready(e) = we_state.get()
            && e.can_edit
        {
            load_part_tickets(e.id.clone());
        }
    });
    let load_we = move |id: String| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                we_state.set(WeState::Error("D-503".into()));
                return;
            };
            let got = supa.workshop_editor(&s, &id).await;
            if we_open.with_untracked(|o| o.as_ref().map(|o| o.0.as_str()) == Some(id.as_str())) {
                match got {
                    Ok(e) => {
                        basics.fill(&e);
                        audience.fill(&e);
                        sessions.fill(&e);
                        sessions.editing.set(None);
                        seats.fill(&e);
                        form.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    Err(code) => we_state.set(WeState::Error(code.as_str().into())),
                }
            }
            // P1.14: what conditions can be about (profile questions, titles).
            if let Ok(subs) = supa.audience_subjects(&s).await {
                audience.subjects.set(subs);
            }
            // P1.15: the rooms already used.
            if let Ok(rooms) = supa.known_rooms(&s).await {
                sessions.rooms.set(rooms);
            }
        });
    };
    // P1.14 "161 people can see it, 118 can apply": counted again as the rule changes,
    // once every condition has its answer; the last answer to arrive for the rule shown wins.
    Effect::new(move |_| {
        let rule = audience.rule.get();
        if we_part.get() != Some("audience")
            || crate::screens::audience::unfinished(&rule).is_some()
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                return;
            };
            if let Ok(c) = supa.audience_count(&s, &rule).await
                && audience.rule.with_untracked(|r| *r == rule)
            {
                audience.count.set(Some(c));
            }
        });
    });
    // P1.15: the whole list is saved each time (the default room, the sessions in order);
    // the draft reloads so the parts list follows.
    let save_sessions_list =
        move |list: Vec<wameedh_supa::workshops::WorkshopSession>,
              done: Callback<Result<(), wameedh_core::ErrorCode>>| {
            let Some((id, _)) = we_open.get_untracked() else {
                return;
            };
            let room = sessions.default_room.get_untracked().trim().to_string();
            leptos::task::spawn_local(async move {
                let (Some(supa), Some(s)) =
                    (crate::session::supa(), account.session.get_untracked())
                else {
                    done.run(Err(wameedh_core::ErrorCode::D503));
                    return;
                };
                let got = supa.save_workshop_sessions(&s, &id, &room, &list).await;
                if got.is_ok()
                    && let Ok(e) = supa.workshop_editor(&s, &id).await
                {
                    basics.fill(&e);
                    sessions.fill(&e);
                    we_state.set(WeState::Ready(Box::new(e)));
                    if let Ok(rooms) = supa.known_rooms(&s).await {
                        sessions.rooms.set(rooms);
                    }
                }
                done.run(got);
            });
        };
    let save_sessions = Callback::new(move |_| {
        use crate::screens::sessions::ListState;
        if sessions.state.get_untracked() == ListState::Saving {
            return;
        }
        sessions.state.set(ListState::Saving);
        save_sessions_list(
            sessions.sessions.get_untracked(),
            Callback::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.state.set(match got {
                    Ok(()) => ListState::Idle,
                    Err(code) => ListState::Failed(code),
                })
            }),
        );
    });
    // The session editor: who has the room then, if anyone, before saving; saved, it goes
    // back to the list.
    let save_session = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        sessions.edit_state.set(EditState::Saving);
        let edited = sessions.edited();
        let room = sessions.effective_room();
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                sessions
                    .edit_state
                    .set(EditState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            if let (false, Some(day), Some(a), Some(b)) = (
                room.is_empty(),
                edited.day.as_deref(),
                edited.starts.as_deref(),
                edited.ends.as_deref(),
            ) {
                match supa.room_taken(&s, &id, None, &room, day, a, b).await {
                    Ok(Some(clash)) => {
                        sessions
                            .edit_state
                            .set(EditState::Taken(room, day.to_string(), clash));
                        return;
                    }
                    Ok(None) => {}
                    Err(code) => {
                        sessions.edit_state.set(EditState::Failed(code));
                        return;
                    }
                }
            }
            save_sessions_list(
                sessions.with_edited(),
                Callback::new(move |got: Result<(), wameedh_core::ErrorCode>| match got {
                    Ok(()) => {
                        sessions.edit_state.set(EditState::Idle);
                        sessions.editing.set(None);
                    }
                    Err(code) => sessions.edit_state.set(EditState::Failed(code)),
                }),
            );
        });
    });
    let delete_session = Callback::new(move |_| {
        use crate::screens::sessions::ListState;
        let Some(i) = sessions.deleting.get_untracked() else {
            return;
        };
        let mut list = sessions.sessions.get_untracked();
        if i < list.len() {
            list.remove(i);
        }
        sessions.state.set(ListState::Saving);
        save_sessions_list(
            list,
            Callback::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.deleting.set(None);
                match got {
                    Ok(()) => {
                        sessions.state.set(ListState::Idle);
                        sessions.editing.set(None);
                    }
                    Err(code) => sessions.state.set(ListState::Failed(code)),
                }
            }),
        );
    });
    // P1.17: the groups are saved whole; the draft reloads so the list and parts follow.
    let save_groups_list =
        move |list: Vec<wameedh_supa::workshops::WorkshopGroup>,
              done: Callback<Result<(), wameedh_core::ErrorCode>>| {
            let Some((id, _)) = we_open.get_untracked() else {
                return;
            };
            leptos::task::spawn_local(async move {
                let (Some(supa), Some(s)) =
                    (crate::session::supa(), account.session.get_untracked())
                else {
                    done.run(Err(wameedh_core::ErrorCode::D503));
                    return;
                };
                let got = supa.save_workshop_groups(&s, &id, &list).await;
                if got.is_ok()
                    && let Ok(e) = supa.workshop_editor(&s, &id).await
                {
                    basics.fill(&e);
                    sessions.fill(&e);
                    we_state.set(WeState::Ready(Box::new(e)));
                    if let Ok(rooms) = supa.known_rooms(&s).await {
                        sessions.rooms.set(rooms);
                    }
                }
                done.run(got);
            });
        };
    // A group (or one of its sessions): its rooms are checked against this workshop's other
    // groups, then against everything else, before it is saved. Saved from a group's
    // session, the group editor stays open on it.
    let save_group = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some((id, name)) = we_open.get_untracked() else {
            return;
        };
        let lang = ui.lang.get_untracked();
        let list = sessions.groups_with_edited(lang);
        if let Some((room, day, clash)) = sessions.group_clash(&list, &name) {
            sessions.g_state.set(EditState::Taken(room, day, clash));
            return;
        }
        sessions.g_state.set(EditState::Saving);
        let g = sessions.edited_group();
        let at = sessions
            .group
            .get_untracked()
            .flatten()
            .unwrap_or(list.len() - 1);
        let slots: Vec<_> = sessions
            .sessions
            .get_untracked()
            .iter()
            .map(|s| sessions.slot(&g, s))
            .collect();
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                sessions
                    .g_state
                    .set(EditState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            let gid = (!g.id.is_empty()).then_some(g.id.as_str());
            for slot in &slots {
                let (Some(room), Some(day), Some(a), Some(b)) = (
                    slot.room.as_deref(),
                    slot.day.as_deref(),
                    slot.starts.as_deref(),
                    slot.ends.as_deref(),
                ) else {
                    continue;
                };
                match supa.room_taken(&s, &id, gid, room, day, a, b).await {
                    Ok(Some(clash)) => {
                        sessions
                            .g_state
                            .set(EditState::Taken(room.into(), day.into(), clash));
                        return;
                    }
                    Ok(None) => {}
                    Err(code) => {
                        sessions.g_state.set(EditState::Failed(code));
                        return;
                    }
                }
            }
            save_groups_list(
                list,
                Callback::new(move |got: Result<(), wameedh_core::ErrorCode>| match got {
                    Ok(()) => {
                        sessions.g_state.set(EditState::Idle);
                        if sessions.g_session.get_untracked().is_some() {
                            sessions.g_session.set(None);
                            sessions.group.set(Some(Some(at)));
                        } else {
                            sessions.group.set(None);
                        }
                    }
                    Err(code) => sessions.g_state.set(EditState::Failed(code)),
                }),
            );
        });
    });
    let delete_group = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some(i) = sessions.group.get_untracked().flatten() else {
            return;
        };
        let mut list = sessions.groups.get_untracked();
        if i < list.len() {
            list.remove(i);
        }
        sessions.g_state.set(EditState::Saving);
        save_groups_list(
            list,
            Callback::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.g_deleting.set(false);
                match got {
                    Ok(()) => {
                        sessions.g_state.set(EditState::Idle);
                        sessions.group.set(None);
                    }
                    Err(code) => sessions.g_state.set(EditState::Failed(code)),
                }
            }),
        );
    });
    // P1.18: saved, the draft reloads so the part's line follows.
    let save_seats = Callback::new(move |_| {
        use crate::screens::seats::SeatsState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let Some(n) = seats.seat_count() else {
            seats.state.set(SeatsState::NoSeats);
            return;
        };
        seats.state.set(SeatsState::Saving);
        let public = seats.public.get_untracked();
        let closes = seats.closes.get_untracked();
        let at = seats.closes_at();
        let hours = seats.hour_count();
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                seats
                    .state
                    .set(SeatsState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa
                .save_workshop_seats(&s, &id, n, public, &closes, at.as_deref(), hours)
                .await
            {
                Ok(()) => {
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        seats.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    seats.state.set(SeatsState::Idle);
                }
                Err(code) => seats.state.set(SeatsState::Failed(code)),
            }
        });
    });
    // P1.19: every change saves the whole form; a change during a save saves again once
    // it's back. New questions take the ids given back, and the draft's line follows.
    // P1.23: publishes the draft as it is; the editor reloads behind the published page.
    let publish_workshop = Callback::new(move |_| {
        use crate::screens::publish::PublishState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        if publish.state.get_untracked() == PublishState::Publishing {
            return;
        }
        publish.state.set(PublishState::Publishing);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                publish
                    .state
                    .set(PublishState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.publish_workshop(&s, &id).await {
                Ok(p) => {
                    publish.open.set(false);
                    we_state.update(|w| {
                        if let WeState::Ready(e) = w {
                            e.published = true;
                        }
                    });
                    publish.state.set(PublishState::Published(p));
                }
                Err(code) => publish.state.set(PublishState::Failed(code)),
            }
        });
    });
    let save_form = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        if form.saving.get_untracked() {
            form.again.set(true);
            return;
        }
        form.saving.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                form.failed.set(Some(wameedh_core::ErrorCode::D503));
                form.saving.set(false);
                return;
            };
            loop {
                form.again.set(false);
                let none = form.no_questions.get_untracked();
                let qs = form.questions.get_untracked();
                match supa.save_workshop_form(&s, &id, none, &qs).await {
                    Ok(ids) => {
                        form.failed.set(None);
                        if !form.again.get_untracked() {
                            form.questions.update(|q| {
                                for (x, id) in q.iter_mut().zip(ids) {
                                    x.id = id;
                                }
                            });
                        }
                        we_state.update(|w| {
                            if let WeState::Ready(e) = w {
                                e.no_questions = none;
                                e.questions = qs.clone();
                                e.filled.insert("form".into(), none || !qs.is_empty());
                            }
                        });
                    }
                    Err(code) => form.failed.set(Some(code)),
                }
                if !form.again.get_untracked() {
                    break;
                }
            }
            form.saving.set(false);
        });
    });
    let save_audience = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let rule = audience.rule.get_untracked();
        if audience.saving.get_untracked() || crate::screens::audience::unfinished(&rule).is_some()
        {
            return;
        }
        audience.saving.set(true);
        audience.failed.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                audience.saving.set(false);
                audience.failed.set(Some("D-503".into()));
                return;
            };
            match supa.save_workshop_audience(&s, &id, &rule).await {
                Ok(()) => {
                    // The list's Audience line and check follow; the rule stays as typed.
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        basics.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                }
                Err(code) => audience.failed.set(Some(code.as_str().into())),
            }
            audience.saving.set(false);
        });
    });
    let open_editor = move |id: String, name: String| {
        we_state.set(WeState::Loading);
        we_tickets.parts.set(Vec::new());
        we_tickets.open.set(false);
        we_tickets.draft.set(None);
        tickets_of.set(None);
        publish.open.set(false);
        publish
            .state
            .set(crate::screens::publish::PublishState::Ready);
        we_part.set(pc.get_untracked().then_some("basics"));
        we_open.set(Some((id.clone(), name)));
        load_we(id);
    };
    // P1.13 Artwork: the picture goes to the club's Drive and is the workshop's as soon as it
    // is there; removed, it is taken away once Undo is over.
    let artwork = crate::screens::artwork::ArtworkForm::new();
    let reload_we = move |id: String| async move {
        if let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            && let Ok(e) = supa.workshop_editor(&s, &id).await
            && we_open.with_untracked(|o| o.as_ref().is_some_and(|o| o.0 == id))
        {
            we_state.set(WeState::Ready(Box::new(e)));
        }
    };
    let send_picture = Callback::new(move |id: String| {
        use crate::controls::UploadState;
        use crate::screens::artwork::refused;
        let Some(file) = artwork.file.get_value() else {
            return;
        };
        let of = id.clone();
        let say = move |st: UploadState| {
            artwork.sending.update(|s| {
                if let Some(s) = s.as_mut().filter(|s| s.workshop == of) {
                    s.state = st;
                }
            });
        };
        say(UploadState::Uploading(0));
        // A new one takes its place, so there is nothing left to remove.
        artwork.removed.update(|l| l.retain(|(w, _)| *w != id));
        leptos::task::spawn_local(async move {
            let got: Result<(), String> = async {
                let (Some(supa), Some(s)) =
                    (crate::session::supa(), account.session.get_untracked())
                else {
                    return Err("D-503".to_string());
                };
                let code = |c: wameedh_core::ErrorCode| c.as_str().to_string();
                let url = supa
                    .workshop_picture_link(&s, &id, &file.type_(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let progress = say.clone();
                let sent = crate::screens::apply::send_to_drive(&url, &file, move |p| {
                    progress(UploadState::Uploading(p))
                })
                .await?;
                supa.finish_workshop_picture(&s, &sent).await.map_err(code)
            }
            .await;
            match got {
                Ok(()) => {
                    reload_we(id.clone()).await;
                    artwork.file.set_value(None);
                    artwork.sending.update(|s| {
                        if s.as_ref().is_some_and(|s| s.workshop == id) {
                            *s = None;
                        }
                    });
                }
                Err(code) => say(refused(ui.lang.get_untracked(), &code)),
            }
        });
    });
    let undo_picture = Callback::new(move |id: String| {
        artwork.removed.update(|l| l.retain(|(w, _)| *w != id));
    });
    let picture_turn = StoredValue::new(0u32);
    let remove_picture = Callback::new(move |id: String| {
        picture_turn.update_value(|n| *n += 1);
        let mine = (id.clone(), picture_turn.get_value());
        artwork.removed.update(|l| l.push(mine.clone()));
        set_timeout(
            move || {
                if !artwork.removed.with_untracked(|l| l.contains(&mine)) {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let got = match (crate::session::supa(), account.session.get_untracked()) {
                        (Some(supa), Some(s)) => supa.remove_workshop_picture(&s, &id).await,
                        _ => Err(wameedh_core::ErrorCode::D503),
                    };
                    match got {
                        Ok(()) => reload_we(id.clone()).await,
                        Err(code) => artwork
                            .failed
                            .set(Some((id.clone(), code.as_str().to_string()))),
                    }
                    artwork.removed.update(|l| l.retain(|x| *x != mine));
                });
            },
            crate::session::UNDO_FOR,
        );
    });
    let save_basics = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        basics.state.set(BasicsState::Saving);
        let (n, su, de) = (
            basics.name.get_untracked().trim().to_string(),
            basics.summary.get_untracked().trim().to_string(),
            basics.description.get_untracked().trim().to_string(),
        );
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                basics
                    .state
                    .set(BasicsState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.save_workshop_basics(&s, &id, &n, &su, &de).await {
                Ok(()) => {
                    // The draft reloads (its parts and their checks), then says Saved.
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        basics.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    basics.state.set(BasicsState::Saved);
                }
                Err(wameedh_core::ErrorCode::D409) => basics.state.set(BasicsState::Taken),
                Err(code) => basics.state.set(BasicsState::Failed(code)),
            }
        });
    });
    // Basics changed while offline save by themselves once the connection is back (140:11800).
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true)
            && !now
            && we_open.get_untracked().is_some()
            && basics.changed()
            && !basics.name.with_untracked(|n| n.trim().is_empty())
            && basics.summary_len() <= crate::screens::workshop_editor::SUMMARY_MAX
        {
            save_basics.run(());
        }
        now
    });
    // Deleted: back to the list without it, with Undo for 6 seconds; then the database
    // deletes it.
    let delete_for_good = move |d: DeletedDraft| {
        leptos::task::spawn_local(async move {
            let got = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.delete_workshop(&s, &d.id).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            if let Err(code) = got {
                deleted_draft.set(Some(DeletedDraft {
                    step: DeleteStep::Failed(code),
                    ..d
                }));
            }
        });
    };
    let delete_draft = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let name = match we_state.get_untracked() {
            WeState::Ready(e) => e.name.clone(),
            _ => return,
        };
        // One more before the last one's Undo is over: that one goes now.
        if let Some(before) = deleted_draft.get_untracked()
            && before.step == DeleteStep::Undo
        {
            delete_for_good(before);
        }
        let d = DeletedDraft {
            id,
            name,
            step: DeleteStep::Undo,
        };
        deleted_draft.set(Some(d.clone()));
        we_open.set(None);
        load_wm();
        set_timeout(
            move || {
                if deleted_draft.get_untracked().as_ref() == Some(&d) {
                    deleted_draft.set(Some(DeletedDraft {
                        step: DeleteStep::Gone,
                        ..d.clone()
                    }));
                    delete_for_good(d);
                }
            },
            crate::session::UNDO_FOR,
        );
    });
    let open_new_workshop = Callback::new(move |_| {
        nw_name.set(String::new());
        nw_state.set(NewState::Typing);
        nw_open.set(true);
    });
    // Created: the dialog closes and the draft opens in the editor (P1.12).
    let create_workshop = Callback::new(move |name: String| {
        nw_state.set(NewState::Creating);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                nw_state.set(NewState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.create_workshop(&s, &name).await {
                Ok(id) => {
                    nw_open.set(false);
                    nw_state.set(NewState::Typing);
                    open_editor(id, name.clone());
                }
                Err(wameedh_core::ErrorCode::D409) => nw_state.set(NewState::Taken),
                Err(code) => nw_state.set(NewState::Failed(code)),
            }
        });
    });
    let wm_screen = move |phone: bool| {
        view! {
            <Show when=move || we_open.with(Option::is_none)
                fallback=move || view! {
                    <WorkshopEditor state=we_state phone=phone part=we_part basics=basics
                        name=Signal::derive(move || we_open.get().map(|o| o.1).unwrap_or_default())
                        on_save_basics=save_basics offline=offline
                        audience=audience on_save_audience=save_audience catalogue=catalogue
                        sessions=sessions on_save_sessions=save_sessions on_save_session=save_session
                        on_delete_session=delete_session on_save_group=save_group on_delete_group=delete_group
                        artwork=artwork on_send_picture=send_picture on_remove_picture=remove_picture on_undo_picture=undo_picture
                        seats=seats on_save_seats=save_seats form=form on_save_form=save_form publish=publish on_publish=publish_workshop
                        tickets=we_tickets on_send_tickets=send_tickets on_delete=delete_draft
                        on_retry=Callback::new(move |_| if let Some((id, _)) = we_open.get_untracked() {
                            we_state.set(WeState::Loading);
                            load_we(id);
                        })
                        on_back=Callback::new(move |_| { we_open.set(None); load_wm(); }) />
                }>
                <WorkshopManagement state=wm_state phone=phone on_new=open_new_workshop
                    on_ticket=Callback::new(move |k: wameedh_supa::workshops::MyTicket| {
                        open_editor(k.workshop, k.name);
                        if let Some(p) = crate::screens::workshop_editor::opening(&k.part) {
                            we_part.set(Some(p));
                        }
                    })
                    on_send=Callback::new(move |(id, name): (String, String)| {
                        tickets_of.set(Some(id.clone()));
                        we_tickets.open_draft(name);
                        load_part_tickets(id);
                    })
                    archive_open=wm_archive archived=wm_archived on_archive=archive_workshop
                    deleted=deleted_draft on_undo=Callback::new(move |_| deleted_draft.set(None))
                    on_open=Callback::new(move |id: String| {
                        let name = match wm_state.get_untracked() {
                            WmState::Ready(m) => m
                                .drafts
                                .into_iter()
                                .map(|d| (d.id, d.name))
                                .chain(m.published.into_iter().chain(m.archive).map(|w| (w.id, w.name)))
                                .find(|d| d.0 == id)
                                .map(|d| d.1),
                            _ => None,
                        };
                        open_editor(id, name.unwrap_or_default());
                    })
                    on_retry=Callback::new(move |_| load_wm())
                    on_back=Callback::new(move |_| phone_tool.set(None)) />
                <crate::screens::part_tickets::TicketsSheet form=we_tickets on_send=send_tickets />
            </Show>
            <NewWorkshopSheet open=nw_open state=nw_state name=nw_name on_create=create_workshop />
        }
    };
    // P0.33 Powers list: Ctrl K "Powers", inside People, for whoever sees Titles and powers.
    use crate::screens::powers_list::{PowersList, PowersState};
    let powers_open = RwSignal::new(false);
    let powers_state = RwSignal::new(PowersState::Loading);
    let load_powers = move || {
        powers_state.set(PowersState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                powers_state.set(PowersState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.powers_list(&s).await {
                Ok(rows) => powers_state.set(PowersState::Ready(rows)),
                Err(code) => powers_state.set(PowersState::Error(code.as_str().into())),
            }
        });
    };
    // P0.34 Titles: Ctrl K "Titles", inside People, for the app admin.
    use crate::screens::titles::{SaveState as TitleSaveState, TitleSave, Titles, TitlesState};
    let titles_open = RwSignal::new(false);
    let titles_state = RwSignal::new(TitlesState::Loading);
    let title_open = RwSignal::new(None::<String>);
    let title_save = RwSignal::new(TitleSaveState::Idle);
    let load_titles = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                titles_state.set(TitlesState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.titles_overview(&s).await {
                Ok(list) => {
                    if title_open.get_untracked().is_none() {
                        title_open.set(list.first().map(|ti| ti.id.clone()));
                    }
                    titles_state.set(TitlesState::Ready(list));
                }
                Err(code) => titles_state.set(TitlesState::Error(code.as_str().into())),
            }
        });
    };
    let save_title = Callback::new(move |r: TitleSave| {
        title_save.set(TitleSaveState::Saving);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                title_save.set(TitleSaveState::Failed("D-503".into()));
                return;
            };
            match supa
                .save_title(&s, r.id.as_deref(), &r.name, r.on_board, &r.powers)
                .await
            {
                Ok((id, n)) => {
                    title_open.set(Some(id));
                    load_titles();
                    title_save.set(TitleSaveState::Saved(n));
                }
                Err(code) => title_save.set(TitleSaveState::Failed(code.as_str().into())),
            }
        });
    });
    let delete_title = Callback::new(move |id: String| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                title_save.set(TitleSaveState::Failed("D-503".into()));
                return;
            };
            match supa.delete_title(&s, &id).await {
                Ok(()) => {
                    title_open.set(None);
                    title_save.set(TitleSaveState::Idle);
                    load_titles();
                }
                Err(code) => title_save.set(TitleSaveState::Failed(code.as_str().into())),
            }
        });
    });
    // P0.35 Right to grant powers: Ctrl K, inside People, for the app admin.
    use crate::screens::grant_right::{GrantRight, GrantState};
    let grant_open = RwSignal::new(false);
    let grant_state = RwSignal::new(GrantState::Loading);
    let grant_failed = RwSignal::new(None::<String>);
    let load_grant = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                grant_state.set(GrantState::Error("D-503".into()));
                return;
            };
            match supa.grant_right_list(&s).await {
                Ok(list) => grant_state.set(GrantState::Ready(list)),
                Err(code) => grant_state.set(GrantState::Error(code.as_str().into())),
            }
        });
    };
    let change_grant = move |add: bool, id: String| {
        grant_failed.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                grant_failed.set(Some("D-503".into()));
                return;
            };
            let done = if add {
                supa.give_grant_right(&s, &id).await
            } else {
                supa.take_grant_right(&s, &id).await
            };
            match done {
                Ok(()) => load_grant(),
                Err(code) => grant_failed.set(Some(code.as_str().into())),
            }
        });
    };
    let grant_people = Signal::derive(move || match people_state.get() {
        PeopleState::Ready(list) => Some(list),
        _ => None,
    });
    // One way to open each page, shared by Ctrl K, the rows that lead to it (People's
    // Titles and powers, Settings' The app) and the phone (15 Dec: every page has a way in
    // from the app).
    let open_grant = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        titles_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        grant_failed.set(None);
        grant_state.set(GrantState::Loading);
        grant_open.set(true);
        if !people_loaded.get_untracked() {
            load_people();
        }
        load_grant();
    });
    // P0.47 Past years: Ctrl K for the app admin, under People (Figma lights People).
    use crate::screens::past_years::{PastYears, YearMessage, YearState};
    let past_open = RwSignal::new(false);
    let past_year = RwSignal::new({
        let d = js_sys::Date::new_0();
        crate::screens::past_years::past_years_list(d.get_full_year() as i32, d.get_month() + 1)
            .first()
            .copied()
            .unwrap_or(2025)
            .to_string()
    });
    let past_state = RwSignal::new(YearState::Loading);
    let past_msg = RwSignal::new(None::<YearMessage>);
    let past_saving = RwSignal::new(false);
    let past_titles = RwSignal::new(Vec::<wameedh_supa::people::GivableTitle>::new());
    // What Undo puts back: someone as they were before the last save.
    let past_undo = RwSignal::new(None::<wameedh_supa::people::PastSave>);
    let load_past = move || {
        past_state.set(YearState::Loading);
        let y = past_year.get_untracked().parse::<i32>().unwrap_or(2025);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                past_state.set(YearState::Error("D-503".into()));
                return;
            };
            if past_titles.with_untracked(Vec::is_empty)
                && let Ok(ts) = supa.titles_to_give(&s).await
            {
                past_titles.set(ts);
            }
            match supa.past_year(&s, y).await {
                Ok(list) => past_state.set(YearState::Ready(list)),
                Err(code) => past_state.set(YearState::Error(code.as_str().into())),
            }
        });
    };
    Effect::new(move |prev: Option<String>| {
        let y = past_year.get();
        if prev.is_some_and(|p| p != y) && past_open.get_untracked() {
            past_msg.set(None);
            past_undo.set(None);
            load_past();
        }
        y
    });
    let save_past = move |save: wameedh_supa::people::PastSave, text: Option<String>| {
        // Before: what this someone had, for Undo.
        let before = match past_state.get_untracked() {
            YearState::Ready(list) => {
                list.into_iter()
                    .find(|p| match (&save.old_person, &save.old_name) {
                        (Some(id), _) => p.person.as_ref() == Some(id),
                        (None, Some(n)) => {
                            p.person.is_none() && p.full_name.eq_ignore_ascii_case(n)
                        }
                        _ => false,
                    })
            }
            _ => None,
        };
        past_saving.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                past_saving.set(false);
                return;
            };
            let lang = ui.lang.get_untracked();
            match supa.save_past_someone(&s, &save).await {
                Ok(()) => {
                    past_undo.set(text.is_some().then(|| {
                        wameedh_supa::people::PastSave {
                            year: save.year,
                            old_person: save.person.clone(),
                            old_name: save.person.is_none().then(|| save.full_name.clone()),
                            full_name: before
                                .as_ref()
                                .map(|b| b.full_name.clone())
                                .unwrap_or_else(|| save.full_name.clone()),
                            person: before
                                .as_ref()
                                .and_then(|b| b.person.clone())
                                .or(save.old_person.clone()),
                            titles: before
                                .map(|b| b.titles.into_iter().filter_map(|x| x.title_id).collect())
                                .unwrap_or_default(),
                        }
                    }));
                    past_msg.set(text.map(|text| YearMessage { ok: true, text }));
                    load_past();
                }
                Err(code) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("code", code.as_str());
                    past_msg.set(Some(YearMessage {
                        ok: false,
                        text: crate::i18n::t(lang, "past-not-saved", Some(&a)),
                    }));
                }
            }
            past_saving.set(false);
        });
    };
    let open_past = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        past_msg.set(None);
        past_undo.set(None);
        past_open.set(true);
        if !people_loaded.get_untracked() {
            load_people();
        }
        load_past();
    });
    let past_screen = move |phone: bool| {
        let d = js_sys::Date::new_0();
        let years = crate::screens::past_years::past_years_list(
            d.get_full_year() as i32,
            d.get_month() + 1,
        );
        view! {
            <PastYears year=past_year years=years state=past_state message=past_msg titles=past_titles
                people=Signal::derive(move || match people_state.get() {
                    PeopleState::Ready(list) => list,
                    _ => Vec::new(),
                })
                saving=past_saving
                on_save=Callback::new(move |(save, text): (wameedh_supa::people::PastSave, String)| save_past(save, Some(text)))
                on_retry=Callback::new(move |_| load_past())
                on_undo=Callback::new(move |_| {
                    if let Some(u) = past_undo.get_untracked() {
                        past_undo.set(None);
                        past_msg.set(None);
                        save_past(u, None);
                    }
                })
                phone=phone on_back=Callback::new(move |_| past_open.set(false)) />
        }
    };
    // P0.48 Handover: Ctrl K for the handover power (the app admin holds it), under People.
    use crate::screens::handover::{HandoverScreen, HandoverState};
    let handover_open = RwSignal::new(false);
    let handover_state = RwSignal::new(HandoverState::Loading);
    let handover_msg = RwSignal::new(None::<YearMessage>);
    let handover_busy = RwSignal::new(false);
    let hands_over = Signal::derive(move || account.powers.with(|p| p.get("handover").edit));
    let load_handover = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_state.set(HandoverState::Error("D-503".into()));
                return;
            };
            match supa.handover(&s).await {
                Ok(h) => handover_state.set(HandoverState::Ready(h)),
                Err(code) => handover_state.set(HandoverState::Error(code.as_str().into())),
            }
        });
    };
    let open_handover = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        past_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        handover_msg.set(None);
        handover_state.set(HandoverState::Loading);
        handover_open.set(true);
        if !people_loaded.get_untracked() {
            load_people();
        }
        load_handover();
    });
    let handover_fail = move |key: &'static str, code: wameedh_core::ErrorCode| {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("code", code.as_str());
        let key = if key == "handover-not-set" && code.as_str() == "D-503" {
            "handover-not-set-503"
        } else {
            key
        };
        handover_msg.set(Some(YearMessage {
            ok: false,
            text: crate::i18n::t(ui.lang.get_untracked(), key, Some(&a)),
        }));
    };
    let choose_handover = Callback::new(move |(title, person): (String, String)| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_busy.set(false);
                return;
            };
            match supa.choose_handover(&s, &title, &person).await {
                Ok(()) => {
                    handover_msg.set(None);
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-saved", code),
            }
            handover_busy.set(false);
        });
    });
    let set_handover = Callback::new(move |_: ()| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_fail("handover-not-set", wameedh_core::ErrorCode::D503);
                handover_busy.set(false);
                return;
            };
            match supa.set_handover(&s).await {
                Ok(done) => {
                    let lang = ui.lang.get_untracked();
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set(
                        "day",
                        crate::screens::handover::day_with_weekday(lang, &done.on_day),
                    );
                    a.set("n", done.told);
                    handover_msg.set(Some(YearMessage {
                        ok: true,
                        text: crate::i18n::t(lang, "handover-set", Some(&a)),
                    }));
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-set", code),
            }
            handover_busy.set(false);
        });
    });
    let cancel_handover = Callback::new(move |_: ()| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_busy.set(false);
                return;
            };
            match supa.cancel_handover(&s).await {
                Ok(()) => {
                    handover_msg.set(Some(YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "handover-cancelled", None),
                    }));
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-saved", code),
            }
            handover_busy.set(false);
        });
    });
    let handover_screen = move |phone: bool| {
        view! {
            <HandoverScreen state=handover_state message=handover_msg
                people=Signal::derive(move || match people_state.get() {
                    PeopleState::Ready(list) => list,
                    _ => Vec::new(),
                })
                busy=handover_busy on_choose=choose_handover on_set=set_handover on_cancel=cancel_handover
                on_open_past=Callback::new(move |y: i32| {
                    handover_open.set(false);
                    past_year.set(y.to_string());
                    open_past.run(());
                })
                on_retry=Callback::new(move |_| load_handover())
                phone=phone on_back=Callback::new(move |_| handover_open.set(false)) />
        }
    };
    let open_titles = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        title_save.set(TitleSaveState::Idle);
        titles_state.set(TitlesState::Loading);
        titles_open.set(true);
        load_titles();
    });
    let open_powers = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        titles_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        powers_open.set(true);
        load_powers();
    });
    // Profile questions live in People (abdallah, 16 Dec: "not in settings but in people").
    let open_pq = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        titles_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        pq_failed.set(None);
        pq_list.set(MEMBERS);
        pq_editing.set(None);
        fonts_open.set(false);
        pq_open.set(true);
        load_pq();
    });
    let open_fonts = Callback::new(move |_: ()| {
        if pc.get_untracked() {
            pc_section.set("settings");
        }
        fonts_state.set(FontsState::Idle);
        ul_open.set(false);
        fonts_open.set(true);
        load_fonts();
    });
    let open_ul = Callback::new(move |_: ()| {
        if pc.get_untracked() {
            pc_section.set("settings");
        }
        fonts_open.set(false);
        ul_note.set(None);
        ul_open.set(true);
        load_ul();
    });
    let palette_pages = Signal::derive(move || {
        let mut pages = vec![
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Search,
                title: crate::i18n::t(ui.lang.get(), "search-workshops", None),
                meta: None,
                run: open_search,
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "boards-title", None),
                meta: None,
                run: Callback::new(move |_| {
                    pc_section.set("club");
                    boards_open.set(true);
                    profile_open.set(None);
                    load_boards();
                }),
            },
        ];
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "grant-title", None),
                meta: None,
                run: open_grant,
            });
        }
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "titles-title", None),
                meta: None,
                run: open_titles,
            });
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "past-title", None),
                meta: None,
                run: open_past,
            });
        }
        if hands_over.get() {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "handover-menu", None),
                meta: None,
                run: open_handover,
            });
        }
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Manage,
                title: crate::i18n::t(ui.lang.get(), "pq-title", None),
                meta: None,
                run: open_pq,
            });
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Manage,
                title: crate::i18n::t(ui.lang.get(), "fonts-title", None),
                meta: None,
                run: open_fonts,
            });
        }
        if account.powers.with(|p| p.sees("audit_log")) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "audit-title", None),
                meta: None,
                run: Callback::new(move |_| {
                    giving.set(None);
                    person_open.set(None);
                    powers_open.set(false);
                    titles_open.set(false);
                    grant_open.set(false);
                    // The Audit log is its own tool in the Manage group (screen map).
                    pc_section.set("audit");
                }),
            });
        }
        if !account.powers.with(|p| p.sees("titles")) {
            return pages;
        }
        pages.push(crate::controls::PaletteItem {
            icon: crate::icons::Icon::People,
            title: crate::i18n::t(ui.lang.get(), "powers-title", None),
            meta: None,
            run: open_powers,
        });
        pages
    });
    Effect::new(move |_| {
        pc_section.track();
        tab.track();
        powers_open.set(false);
        titles_open.set(false);
        grant_open.set(false);
        past_open.set(false);
        handover_open.set(false);
    });
    // Opening Workshop management, from the sidebar or the Manage tab, loads it.
    Effect::new(move |_| {
        if pc_section.get() == "workshop-management"
            || phone_tool.get() == Some(Tool::WorkshopManagement)
        {
            load_wm();
        }
    });
    Effect::new(move |_| {
        if pc_section.get() == "media" || phone_tool.get() == Some(Tool::Media) {
            np_note.set(None);
            np_open.set(false);
            md_limits.set(false);
            gn_open.set(false);
            md_view.set(MediaView::Albums);
            mu_open.set(false);
            rv_open.set(None);
            pi.open.set(None);
            ms.clear();
            ms.places.set(None);
            load_md();
            load_np();
        }
    });
    // Opening the Audit log, from the sidebar, the Manage tab or Ctrl K, loads it.
    Effect::new(move |_| {
        if pc_section.get() == "audit" || phone_tool.get() == Some(Tool::AuditLog) {
            load_audit();
        }
    });
    let person_name = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.full_name.clone(),
        _ => person_known.get().0,
    });
    let person_gender = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.admin_value("gender"),
        _ => None,
    });
    let suspend_now = Callback::new(move |req: crate::screens::suspend::SuspendRequest| {
        use crate::screens::suspend::SuspendState;
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        suspend_state.set(SuspendState::Sending);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                suspend_state.set(SuspendState::Failed("D-503".into()));
                return;
            };
            match supa
                .suspend_person(&s, &id, req.until.as_deref(), &req.reason)
                .await
            {
                Ok(()) => {
                    person_standing.update(|st| {
                        st.banned = req.until.is_none();
                        st.until = req.until.clone();
                    });
                    suspend_state.set(SuspendState::Idle);
                    suspend_open.set(false);
                }
                Err(code) => suspend_state.set(SuspendState::Failed(code.as_str().into())),
            }
        });
    });
    let end_suspension = Callback::new(move |_| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        suspend_ending.set(true);
        leptos::task::spawn_local(async move {
            if let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
                && supa.end_suspension(&s, &id).await.is_ok()
            {
                person_standing.update(|st| {
                    st.banned = false;
                    st.until = None;
                });
            }
            suspend_ending.set(false);
        });
    });
    let person_username = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.username.clone(),
        _ => None,
    });
    let close_now = Callback::new(move |reason: String| {
        use crate::screens::close_account::CloseState;
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        close_state.set(CloseState::Closing);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                close_state.set(CloseState::Failed("D-503".into()));
                return;
            };
            match supa.close_account(&s, &id, &reason).await {
                Ok(()) => {
                    let c = supa.account_closing(&s, &id).await.unwrap_or_default();
                    close_state.set(CloseState::Closed {
                        on: c.closed_on.clone().unwrap_or_default(),
                        by: c.closed_by.clone(),
                        reason: c.reason.clone(),
                    });
                    person_closing.set(c);
                    load_person(id);
                }
                Err(code) => close_state.set(CloseState::Failed(code.as_str().into())),
            }
        });
    });
    let reopen_now = Callback::new(move |_| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            if let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
                && supa.reopen_account(&s, &id).await.is_ok()
            {
                close_open.set(false);
                load_person(id);
            }
        });
    });
    let unlocks = Signal::derive(move || account.powers.with(|p| p.get("people").edit));
    let unlock_question = Signal::derive(move || {
        let lang = ui.lang.get();
        match (person_state.get(), unlock_key.get()) {
            (PageState::Ready(p), Some(k)) => p
                .answers
                .iter()
                .find(|a| a.key == k)
                .map(|a| a.label.get(lang.tag()).to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    });
    let unlock_first =
        Signal::derive(move || crate::screens::unlock::first_name(&person_name.get()));
    let unlock_now = Callback::new(move |reason: String| {
        use crate::screens::unlock::UnlockState;
        let (Some(id), Some(key)) = (person_open.get_untracked(), unlock_key.get_untracked())
        else {
            return;
        };
        unlock_state.set(UnlockState::Unlocking);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                unlock_state.set(UnlockState::Failed("D-503".into()));
                return;
            };
            match supa.unlock_answer(&s, &id, &key, &reason).await {
                Ok(()) => {
                    unlock_open.set(false);
                    unlock_done.set(true);
                    load_person(id);
                }
                Err(code) => unlock_state.set(UnlockState::Failed(code.as_str().into())),
            }
        });
    });
    // P0.46 Send a notification: from the Person page, to that person, for whoever
    // holds the notify power (edit). A selection from People comes with its phase.
    use crate::screens::notify::{NotifyState, SendNotification};
    let notify_to = RwSignal::new(None::<(Vec<String>, String)>);
    let notify_state = RwSignal::new(NotifyState::Editing);
    let notifies = Signal::derive(move || account.powers.with(|p| p.get("notify").edit));
    // From the Person page on PC it's a dialog (242:112870), closing onto a line under the
    // tabs once sent (242:113261).
    let notify_pc = crate::screens::shell::use_pc();
    let notify_dialog = RwSignal::new(false);
    let notify_dialog_open = RwSignal::new(false);
    Effect::new(move |_| {
        if !notify_dialog_open.get() && notify_dialog.get_untracked() {
            notify_dialog.set(false);
            notify_to.set(None);
        }
    });
    Effect::new(move |_| {
        if let NotifyState::Sent { .. } = notify_state.get()
            && notify_dialog.get_untracked()
        {
            let first = notify_to.with_untracked(|t| {
                t.as_ref()
                    .and_then(|t| t.1.split_whitespace().next().map(str::to_string))
                    .unwrap_or_default()
            });
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("first", first);
            person_done.set(Some(crate::i18n::t(
                ui.lang.get_untracked(),
                "notify-sent-to",
                Some(&a),
            )));
            notify_dialog_open.set(false);
        }
    });
    let open_notify = Callback::new(move |_| {
        if let (Some(id), PageState::Ready(p)) =
            (person_open.get_untracked(), person_state.get_untracked())
        {
            let dialog = notify_pc.get_untracked();
            notify_dialog.set(dialog);
            notify_dialog_open.set(dialog);
            person_done.set(None);
            notify_state.set(NotifyState::Editing);
            notify_to.set(Some((vec![id], p.full_name.clone())));
        }
    });
    let send_notify = Callback::new(move |draft: wameedh_supa::notify::Draft| {
        let Some((people, _)) = notify_to.get_untracked() else {
            return;
        };
        notify_state.set(NotifyState::Sending);
        let lang = ui.lang.get_untracked();
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                notify_state.set(NotifyState::NotSent("D-503".into()));
                return;
            };
            let st = match supa.send_notification(&s, &people, &draft).await {
                Ok(sent) if draft.by_email => {
                    match supa.notify_email(&s, &sent.batch, lang.tag()).await {
                        Ok(()) => NotifyState::Sent {
                            n: sent.sent,
                            emailed: true,
                        },
                        Err(code) => NotifyState::EmailNotSent {
                            n: sent.sent,
                            code: code.as_str().into(),
                        },
                    }
                }
                Ok(sent) => NotifyState::Sent {
                    n: sent.sent,
                    emailed: false,
                },
                Err(code) => NotifyState::NotSent(code.as_str().into()),
            };
            notify_state.set(st);
        });
    });
    let notify_screen = move |phone: bool| {
        view! {
            <SendNotification
                to=Signal::derive(move || notify_to.with(|t| t.as_ref().map(|t| t.1.clone()).unwrap_or_default()))
                count=Signal::derive(move || notify_to.with(|t| t.as_ref().map_or(0, |t| t.0.len() as u32)))
                state=notify_state phone=phone on_send=send_notify
                on_back=Callback::new(move |_| notify_to.set(None)) />
        }
    };
    // Admin view (the people power) opens the Person page in People.
    let profile_screen = move |phone: bool| {
        view! {
            <PublicProfileScreen state=profile_state photo=profile_photo phone=phone
                on_retry=Callback::new(move |_| {
                    if let Some(id) = profile_open.get_untracked() {
                        load_profile(id)
                    }
                })
                on_back=Callback::new(move |_| profile_open.set(None))
                on_admin_view=Callback::new(move |id: String| {
                    profile_open.set(None);
                    if pc.get_untracked() {
                        pc_section.set("people");
                    }
                    open_person.run(id);
                })
                on_share=Callback::new(move |_| {
                    if let Some(id) = profile_open.get_untracked() {
                        crate::screens::public_profile::share(&id);
                    }
                }) />
        }
    };
    // P0.49 Give a star: the Points and stars tab, give one, take one back.
    use crate::screens::stars::{GiveStarSheet, PointsAndStars, StarsState, TakeBackSheet};
    let stars_state = RwSignal::new(StarsState::Loading);
    let stars_msg = RwSignal::new(None::<crate::screens::past_years::YearMessage>);
    let star_give_open = RwSignal::new(false);
    let star_take_open = RwSignal::new(false);
    let star_take = RwSignal::new(None::<(String, u32)>);
    let star_busy = RwSignal::new(false);
    let gives_stars = Signal::derive(move || account.powers.with(|p| p.get("badges").edit));
    let shows_points = Signal::derive(move || {
        account.powers.with(|p| {
            let (b, q) = (p.get("badges"), p.get("points"));
            b.view || b.edit || q.view || q.edit
        })
    });
    let load_stars = move |id: String| {
        stars_state.set(StarsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                stars_state.set(StarsState::Error("D-503".into()));
                return;
            };
            let got = supa.person_stars(&s, &id).await;
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                stars_state.set(match got {
                    Ok(st) => StarsState::Ready(st),
                    Err(code) => StarsState::Error(code.as_str().into()),
                });
            }
        });
    };
    // The tab loads when it's chosen, and again for each person.
    Effect::new(move |_| {
        let on = person_tab.get() == PersonTab::Points;
        if let (true, Some(id)) = (on, person_open.get()) {
            stars_msg.set(None);
            load_stars(id);
        }
    });
    let star_first = move || {
        person_name
            .get_untracked()
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string()
    };
    let star_failed = move |code: wameedh_core::ErrorCode| {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("code", code.as_str());
        stars_msg.set(Some(crate::screens::past_years::YearMessage {
            ok: false,
            text: crate::i18n::t(ui.lang.get_untracked(), "stars-not-saved", Some(&a)),
        }));
    };
    let give_star = Callback::new(move |(reason, count): (String, u32)| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        star_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                star_busy.set(false);
                star_failed(wameedh_core::ErrorCode::D503);
                return;
            };
            let got = supa.give_star(&s, &id, &reason, count).await;
            star_busy.set(false);
            star_give_open.set(false);
            match got {
                Ok(()) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("first", star_first());
                    a.set("n", count);
                    stars_msg.set(Some(crate::screens::past_years::YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "stars-given", Some(&a)),
                    }));
                    load_stars(id);
                }
                Err(code) => star_failed(code),
            }
        });
    });
    let take_back_star = Callback::new(move |_| {
        let (Some(id), Some((star, n))) = (person_open.get_untracked(), star_take.get_untracked())
        else {
            return;
        };
        star_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                star_busy.set(false);
                star_failed(wameedh_core::ErrorCode::D503);
                return;
            };
            let got = supa.take_back_star(&s, &star).await;
            star_busy.set(false);
            star_take_open.set(false);
            match got {
                Ok(()) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("n", n);
                    stars_msg.set(Some(crate::screens::past_years::YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "stars-taken-back", Some(&a)),
                    }));
                    load_stars(id);
                }
                Err(code) => star_failed(code),
            }
        });
    });
    let points_tab = ViewFn::from(move || {
        view! {
            <PointsAndStars state=stars_state message=stars_msg name=person_name
                on_give=Callback::new(move |_| star_give_open.set(true))
                on_take_back=Callback::new(move |(id, n): (String, u32)| {
                    star_take.set(Some((id, n)));
                    star_take_open.set(true);
                })
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_stars(id);
                    }
                }) />
        }
    });
    let points_tab = StoredValue::new(points_tab);
    // P0.31 Log tab (73:14156): the entries about this person; the app admin's notes (R17).
    use crate::screens::person_log::{LogNoteSheet, LogState, PersonLog, PostsReasonSheet};
    let log_state = RwSignal::new(LogState::Loading);
    let shows_log = Signal::derive(move || account.powers.with(|p| p.get("audit_log").view));
    let log_notes = Signal::derive(move || account.powers.with(|p| p.app_admin));
    let note_open = RwSignal::new(false);
    let note_entry = RwSignal::new(0i64);
    let note_start = RwSignal::new(String::new());
    let note_busy = RwSignal::new(false);
    let load_log = move |id: String| {
        log_state.set(LogState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                log_state.set(LogState::Error("D-503".into()));
                return;
            };
            let got = supa.person_log(&s, &id).await;
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                log_state.set(match got {
                    Ok(list) => LogState::Ready(list),
                    Err(code) => LogState::Error(code.as_str().into()),
                });
            }
        });
    };
    Effect::new(move |_| {
        let on = person_tab.get() == PersonTab::Log;
        if let (true, Some(id)) = (on, person_open.get()) {
            load_log(id);
        }
    });
    let save_note = Callback::new(move |note: String| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        let entry = note_entry.get_untracked();
        note_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                note_busy.set(false);
                return;
            };
            let got = supa.set_log_note(&s, entry, &note).await;
            note_busy.set(false);
            if got.is_ok() {
                note_open.set(false);
                load_log(id);
            }
        });
    });
    let log_tab = StoredValue::new(ViewFn::from(move || {
        view! {
            <PersonLog state=log_state catalogue=catalogue notes=log_notes
                phone=!crate::screens::shell::use_pc().get_untracked()
                on_note=Callback::new(move |(entry, note): (i64, String)| {
                    note_entry.set(entry);
                    note_start.set(note);
                    note_open.set(true);
                })
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_log(id);
                    }
                }) />
        }
    }));
    // "Doesn't want to appear in posts" (174:79936): on asks why; off saves at once.
    let posts_on = RwSignal::new(false);
    let posts_saved = RwSignal::new(false);
    let posts_open = RwSignal::new(false);
    let posts_busy = RwSignal::new(false);
    let posts_error = RwSignal::new(None::<String>);
    let switches_posts = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").edit || p.get("pictures").edit)
    });
    Effect::new(move |_| {
        let saved = person_state.with(|st| match st {
            PageState::Ready(p) => p.admin_value("no_posts").as_deref() == Some("true"),
            _ => false,
        });
        posts_saved.set(saved);
        posts_on.set(saved);
        posts_error.set(None);
    });
    let save_posts = move |on: bool, why: String| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        posts_busy.set(true);
        posts_error.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                posts_busy.set(false);
                posts_error.set(Some("D-503".into()));
                posts_on.set(posts_saved.get_untracked());
                return;
            };
            let got = supa.set_no_posts(&s, &id, on, &why).await;
            let page = match got {
                Ok(()) => supa.person_page(&s, &id).await.ok(),
                Err(_) => None,
            };
            // Saved first, so closing the sheet doesn't put the switch back.
            if got.is_ok() {
                posts_saved.set(on);
            }
            posts_busy.set(false);
            posts_open.set(false);
            match got {
                Ok(()) => {
                    if let Some(p) =
                        page.filter(|_| person_open.get_untracked().as_deref() == Some(id.as_str()))
                    {
                        person_state.set(PageState::Ready(Box::new(p)));
                    }
                }
                Err(code) => {
                    posts_error.set(Some(code.as_str().into()));
                    posts_on.set(posts_saved.get_untracked());
                }
            }
        });
    };
    Effect::new(move |_| {
        let on = posts_on.get();
        if on == posts_saved.get_untracked() || posts_busy.get_untracked() {
            return;
        }
        if on {
            posts_open.set(true);
        } else {
            save_posts(false, String::new());
        }
    });
    // P0.31 fill a field (747:487): the people power (edit), or the pictures power where
    // the field lets the media team change it.
    let fill_open = RwSignal::new(false);
    let fill_key = RwSignal::new(None::<String>);
    let fill_busy = RwSignal::new(false);
    let fill_field = Signal::derive(move || {
        let k = fill_key.get()?;
        person_state.with(|st| match st {
            PageState::Ready(p) => p.admin.iter().find(|f| f.key == k).cloned(),
            _ => None,
        })
    });
    let fills_fields = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").edit || p.get("pictures").edit)
    });
    let save_fill = Callback::new(move |(answer, why): (serde_json::Value, String)| {
        let (Some(id), Some(key)) = (person_open.get_untracked(), fill_key.get_untracked()) else {
            return;
        };
        fill_busy.set(true);
        posts_error.set(None);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                fill_busy.set(false);
                fill_open.set(false);
                posts_error.set(Some("D-503".into()));
                return;
            };
            let got = supa.set_admin_answer(&s, &id, &key, &answer, &why).await;
            let page = match got {
                Ok(()) => supa.person_page(&s, &id).await.ok(),
                Err(_) => None,
            };
            fill_busy.set(false);
            fill_open.set(false);
            match got {
                Ok(()) => {
                    if let Some(p) =
                        page.filter(|_| person_open.get_untracked().as_deref() == Some(id.as_str()))
                    {
                        person_state.set(PageState::Ready(Box::new(p)));
                    }
                }
                Err(code) => posts_error.set(Some(code.as_str().into())),
            }
        });
    });
    let posts_first = Signal::derive(move || {
        person_name
            .get()
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string()
    });
    let person_screen = move |phone: bool| {
        let d = js_sys::Date::new_0();
        let today = (d.get_full_year() as i32, d.get_month() + 1, d.get_date());
        let notice = ViewFn::from(move || {
            let st = person_standing.get();
            view! {
                {unlock_done.get().then(|| view! {
                    <crate::screens::unlock::UnlockedNotice first=unlock_first gender=person_gender />
                })}
                {(st.may && st.active()).then(|| view! {
                <crate::screens::suspend::StandingNotice name=person_name gender=person_gender
                    until=Signal::derive(move || person_standing.get().until)
                    ending=suspend_ending on_end=end_suspension />
                })}
            }
        });
        view! {
            <crate::screens::close_account::CloseAccountSheet open=close_open name=person_name
                username=person_username other=Signal::derive(move || person_closing.get().other)
                state=close_state on_close=close_now on_reopen=reopen_now />
            <crate::screens::suspend::SuspendSheet open=suspend_open name=person_name gender=person_gender
                today=today state=suspend_state on_send=suspend_now />
            <crate::screens::unlock::UnlockSheet open=unlock_open question=unlock_question
                first=unlock_first state=unlock_state on_unlock=unlock_now />
            <GiveStarSheet open=star_give_open name=person_name busy=star_busy on_give=give_star />
            <TakeBackSheet open=star_take_open name=person_name
                count=Signal::derive(move || star_take.with(|t| t.as_ref().map_or(1, |t| t.1)))
                busy=star_busy on_take_back=take_back_star />
            <LogNoteSheet open=note_open start=note_start busy=note_busy on_save=save_note />
            <crate::screens::fill_field::FillFieldSheet open=fill_open field=fill_field name=person_name
                busy=fill_busy on_save=save_fill />
            <PostsReasonSheet open=posts_open first=posts_first busy=posts_busy
                on_save=Callback::new(move |why: String| save_posts(true, why))
                on_cancel=Callback::new(move |_| posts_on.set(posts_saved.get_untracked())) />
            {move || (!phone && notify_dialog.get()).then(|| view! {
                <SendNotification
                    to=Signal::derive(move || notify_to.with(|t| t.as_ref().map(|t| t.1.clone()).unwrap_or_default()))
                    count=Signal::stored(1u32) state=notify_state phone=false on_send=send_notify
                    dialog=notify_dialog_open
                    on_back=Callback::new(move |_| notify_dialog_open.set(false)) />
            })}
            <PersonPage state=person_state card=people_card catalogue=catalogue tab=person_tab
                done=person_done
                unlocks=unlocks points_tab=points_tab.get_value() gives_stars=gives_stars
                shows_points=shows_points
                log_tab=log_tab.get_value() shows_log=shows_log
                posts=posts_on switches_posts=switches_posts admin_error=posts_error
                on_star=Callback::new(move |_| {
                    person_tab.set(PersonTab::Points);
                    star_give_open.set(true);
                })
                on_unlock=Callback::new(move |k: String| {
                    unlock_key.set(Some(k));
                    unlock_done.set(false);
                    unlock_open.set(true);
                })
                known=person_known photo=Signal::stored(None::<String>) phone=phone
                gives_titles=gives_titles notice=notice
                closes=Signal::derive(move || {
                    person_closing.get().may && matches!(person_state.get(), PageState::Ready(_))
                })
                on_close_account=Callback::new(move |_| {
                    use crate::screens::close_account::CloseState;
                    let c = person_closing.get_untracked();
                    // A closed account opens on what happened, with Open it again.
                    close_state.set(match c.closed_on {
                        Some(on) => CloseState::Closed { on, by: c.closed_by, reason: c.reason },
                        None => CloseState::Confirm,
                    });
                    close_open.set(true);
                })
                suspends=Signal::derive(move || { let st = person_standing.get(); st.may && !st.active() })
                on_suspend=Callback::new(move |_| {
                    let st = person_standing.get_untracked();
                    if st.may && !st.active() {
                        suspend_state.set(crate::screens::suspend::SuspendState::Idle);
                        suspend_open.set(true);
                    }
                })
                on_give_title=Callback::new(move |_| open_give.run(person_open.get_untracked()))
                on_fill=Callback::new(move |k: String| {
                    if fills_fields.get_untracked() {
                        fill_key.set(Some(k));
                        fill_open.set(true);
                    }
                })
                on_notify=open_notify notifies=notifies
                on_back=Callback::new(move |_| person_open.set(None))
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_person(id);
                    }
                }) />
        }
    };
    Effect::new(move |_| {
        let Some(id) = people_picked.get() else {
            people_card.set(None);
            return;
        };
        people_card.set(Some(CardState::Loading));
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                return;
            };
            let got = supa.person_card(&s, &id).await;
            if people_picked.get_untracked().as_deref() == Some(id.as_str()) {
                people_card.set(Some(match got {
                    Ok(c) => CardState::Ready(c),
                    Err(_) => CardState::Failed,
                }));
            }
        });
    });
    let people_screen = move |phone: bool| {
        view! {
            <People state=people_state catalogue=catalogue picked=people_picked card=people_card
                contacts=Signal::derive(move || account.powers.with(|p| p.get("people").view))
                gives_titles=Signal::derive(move || account.powers.with(|p| p.get("titles").edit))
                offline=offline fetched_at=people_at phone=phone
                on_retry=Callback::new(move |_| load_people())
                on_open=open_person
                on_give_title=open_give
                on_titles=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_titles))
                on_powers=Signal::derive(move || account.powers.with(|p| p.sees("titles")).then_some(open_powers))
                on_grant=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_grant))
                on_questions=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_pq)) />
        }
    };

    // Complete your profile (P0.13): the questions and answers are read when it opens;
    // if they can't be read the account is still usable, so the app opens instead.
    let fields = RwSignal::new(None::<Vec<Field>>);
    let photo = RwSignal::new(Photo::None);
    let saving = RwSignal::new(SaveState::Idle);
    let open_profile = move || {
        fields.set(None);
        photo.set(Photo::None);
        saving.set(SaveState::Idle);
        route.set(Route::Profile);
        leptos::task::spawn_local(async move {
            let loaded = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => profile::load(&supa, &s, photo).await,
                _ => None,
            };
            match loaded {
                Some(f) => fields.set(Some(f)),
                None => route.set(Route::Tabs),
            }
        });
    };
    let save_profile = Callback::new(move |_| {
        let Some(list) = fields.get_untracked() else {
            return;
        };
        let lang = ui.lang.get_untracked();
        let answers = profile::collect(lang, &list);
        saving.set(SaveState::Busy);
        leptos::task::spawn_local(async move {
            let result = match (crate::session::supa(), account.session.get_untracked()) {
                (Some(supa), Some(s)) => supa.save_profile(&s, &answers).await.ok(),
                _ => None,
            };
            match result {
                Some(wameedh_supa::profile::Saved::Locked) => open_profile(),
                Some(saved) => {
                    saving.set(SaveState::Idle);
                    account.load_profile();
                    if profile::apply_saved(lang, &list, &answers, &saved) {
                        route.set(Route::Tabs);
                    }
                }
                None => saving.set(SaveState::NotSaved),
            }
        });
    });

    let send_photo = Callback::new(move |file: web_sys::File| {
        match (crate::session::supa(), account.session.get_untracked()) {
            (Some(supa), Some(s)) => profile::upload_photo(supa, s, photo, file),
            _ => photo.set(Photo::Failed(file.name(), "A-401".into())),
        }
    });

    // Edit profile (P0.19). Opens once the answers and contacts are read; if they can't
    // be, Me stays.
    let edit_form = RwSignal::new(None::<EditForm>);
    let edit_state = RwSignal::new(EditState::Idle);
    let linked = RwSignal::new(Linked::None);
    // The P0.12 code screen is checking a new email from Edit profile.
    let email_change = RwSignal::new(false);
    let open_edit = move || {
        edit_form.set(None);
        photo.set(Photo::None);
        edit_state.set(EditState::Idle);
        route.set(Route::EditProfile);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                route.set(Route::Tabs);
                return;
            };
            let loaded = profile::load(&supa, &s, photo).await;
            let contacts = supa.my_contacts(&s).await;
            let name = match account.profile.get_untracked() {
                Some(p) => Some(p.full_name),
                None => supa.my_profile(&s).await.ok().map(|p| p.full_name),
            };
            match (loaded, contacts, name) {
                (Some(fields), Ok(rows), Some(name)) => {
                    let email = s.user.email.clone().unwrap_or_default();
                    edit_form.set(Some(EditForm::new(
                        &name,
                        &email,
                        fields,
                        ContactField::all(&rows),
                    )));
                }
                _ => route.set(Route::Tabs),
            }
        });
    };
    let to_me = Callback::new(move |_| {
        tab.set(TabId::Me);
        pc_section.set("me");
        route.set(Route::Tabs);
    });
    let edit_from_me = Callback::new(move |_| {
        linked.set(Linked::None);
        open_edit();
    });
    // Leaving Me on PC (the sidebar) leaves Edit profile too.
    Effect::new(move |_| {
        if pc_section.get() != "me" && route.get_untracked() == Route::EditProfile {
            route.set(Route::Tabs);
        }
    });

    // Any choice in the sidebar leaves the tickets and the search, Me included.
    Effect::new(move |before: Option<()>| {
        pc_section.track();
        let opening = search_opening.get_value();
        search_opening.set_value(false);
        if before.is_some()
            && !opening
            && matches!(route.get_untracked(), Route::Tickets | Route::Search)
        {
            route.set(Route::Tabs);
        }
    });

    // GitHub: GitHub's page, then back here (Supabase identity linking).
    let link_github = Callback::new(move |_| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                return;
            };
            let loc = window().location();
            let back = format!(
                "{}{}",
                loc.origin().unwrap_or_default(),
                loc.pathname().unwrap_or_default()
            );
            match supa.auth().link_identity_url(&s, "github", &back).await {
                Ok(url) => {
                    if let Ok(Some(st)) = window().local_storage() {
                        let _ = st.set_item(LINKING_KEY, "github");
                    }
                    let _ = loc.assign(&url);
                }
                Err(_) => linked.set(Linked::Refused("G-502".into())),
            }
        });
    });
    // Back from GitHub: what it answered is in the address; it is cleared at once.
    if let Ok(Some(st)) = window().local_storage()
        && st.get_item(LINKING_KEY).ok().flatten().is_some()
    {
        let _ = st.remove_item(LINKING_KEY);
        let loc = window().location();
        let answer = format!(
            "{}{}",
            loc.search().unwrap_or_default(),
            loc.hash().unwrap_or_default()
        );
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(
                &wasm_bindgen::JsValue::NULL,
                "",
                Some(&loc.pathname().unwrap_or_default()),
            );
        }
        tab.set(TabId::Me);
        pc_section.set("me");
        if answer.contains("error") {
            linked.set(Linked::Refused(
                if answer.contains("identity_already_exists") {
                    "G-409"
                } else {
                    "G-502"
                }
                .into(),
            ));
            open_edit();
        } else {
            leptos::task::spawn_local(async move {
                let synced = match (crate::session::supa(), account.session.get_untracked()) {
                    (Some(supa), Some(s)) => supa.sync_github(&s).await.ok().flatten(),
                    _ => None,
                };
                linked.set(match synced {
                    Some(_) => Linked::Github(None),
                    None => Linked::Refused("G-502".into()),
                });
                open_edit();
            });
        }
    }

    // Verify your email (P0.12)
    let code = RwSignal::new(String::new());
    let verify = RwSignal::new(VerifyState::Idle);
    let resent = RwSignal::new(false);
    let sent_at = RwSignal::new(0.0f64);
    let resend_at = RwSignal::new(0.0f64);
    // A code was just sent to `email`: open P0.12 fresh.
    let open_verify = move |email: String| {
        let now = js_sys::Date::now();
        code.set(String::new());
        verify.set(VerifyState::Idle);
        resent.set(false);
        sent_at.set(now);
        resend_at.set(now + verify_email::RESEND_WAIT_MS);
        route.set(Route::Verify(email));
    };

    let save_edit = Callback::new(move |_| {
        let Some(form) = edit_form.get_untracked() else {
            return;
        };
        let lang = ui.lang.get_untracked();
        let mut answers = profile::collect(lang, &form.fields);
        if let Some(map) = answers.as_object_mut() {
            map.insert(
                "full_name".into(),
                serde_json::json!(form.name.get_untracked().trim()),
            );
        }
        let new_email = form.email.get_untracked().trim().to_string();
        let email_changed = new_email != form.saved_email.get_untracked();
        edit_state.set(EditState::Busy);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                edit_state.set(EditState::NotSaved);
                return;
            };
            match supa.save_profile(&s, &answers).await {
                // Another device saved a locked answer meanwhile: read everything again.
                Ok(wameedh_supa::profile::Saved::Locked) => {
                    open_edit();
                    return;
                }
                Ok(saved) => {
                    if !profile::apply_saved(lang, &form.fields, &answers, &saved) {
                        edit_state.set(EditState::Idle);
                        return;
                    }
                }
                Err(_) => {
                    edit_state.set(EditState::NotSaved);
                    return;
                }
            }
            let (rows, removed) = form.contact_rows();
            if supa.save_contacts(&s, &rows, &removed).await.is_err() {
                edit_state.set(EditState::NotSaved);
                return;
            }
            account.load_profile();
            if email_changed {
                if supa.auth().change_email(&s, &new_email).await.is_err() {
                    edit_state.set(EditState::NotSaved);
                    return;
                }
                edit_state.set(EditState::Idle);
                email_change.set(true);
                open_verify(new_email);
                return;
            }
            form.mark_saved();
            edit_state.set(EditState::Saved);
        });
    });

    // Log in (P0.10)
    let ident = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let login = RwSignal::new(LoginState::Idle);
    let submit_login = Callback::new(move |(i, p): (String, String)| {
        login.set(LoginState::Busy);
        leptos::task::spawn_local(async move {
            match log_in::attempt(i, p).await {
                LoginOutcome::SignedIn(session) => {
                    account.sign_in(*session);
                    password.set(String::new());
                    login.set(LoginState::Idle);
                    route.set(Route::Tabs);
                }
                LoginOutcome::Stay(state) => login.set(state),
                // The right password on an email never verified: a fresh code, P0.12.
                LoginOutcome::Verify(email) => {
                    verify_email::resend(email.clone(), false).await;
                    login.set(LoginState::Idle);
                    open_verify(email);
                }
                LoginOutcome::Closed(standing) => {
                    password.set(String::new());
                    login.set(LoginState::Idle);
                    account.standing.set(Some(standing));
                }
                LoginOutcome::Error(code) => login.set(LoginState::Failed(code)),
            }
        });
    });

    // Forgot password (P0.14): starts with what was typed on Log in.
    let reset_step = RwSignal::new(ResetStep::Identifier);
    let reset = RwSignal::new(ResetState::Idle);
    let reset_code = RwSignal::new(String::new());
    let reset_password = RwSignal::new(String::new());
    let reset_wait = RwSignal::new(0.0f64);
    let open_forgot = Callback::new(move |_| {
        reset_step.set(ResetStep::Identifier);
        reset.set(ResetState::Idle);
        reset_code.set(String::new());
        reset_password.set(String::new());
        route.set(Route::Forgot);
    });
    let send_reset = Callback::new(move |_| {
        reset.set(ResetState::Busy);
        let typed = ident.get_untracked();
        leptos::task::spawn_local(async move {
            match forgot::send(typed).await {
                Ok(Some((account, email))) => {
                    reset_code.set(String::new());
                    reset_wait.set(js_sys::Date::now() + verify_email::RESEND_WAIT_MS);
                    reset.set(ResetState::Idle);
                    reset_step.set(ResetStep::Code { account, email });
                }
                Ok(None) => reset.set(ResetState::Unknown),
                Err(code) => reset.set(ResetState::Failed(code)),
            }
        });
    });
    let check_reset = Callback::new(move |c: String| {
        let ResetStep::Code { account, .. } = reset_step.get_untracked() else {
            return;
        };
        reset.set(ResetState::Busy);
        leptos::task::spawn_local(async move {
            match forgot::check(account, c).await {
                Ok(Ok(session)) => {
                    reset.set(ResetState::Idle);
                    reset_step.set(ResetStep::NewPassword(session));
                }
                Ok(Err(state)) => reset.set(state),
                Err(code) => reset.set(ResetState::Failed(code)),
            }
        });
    });
    let save_reset = Callback::new(move |_| {
        let ResetStep::NewPassword(session) = reset_step.get_untracked() else {
            return;
        };
        reset.set(ResetState::Busy);
        let new = reset_password.get_untracked();
        leptos::task::spawn_local(async move {
            match forgot::save(*session, new).await {
                Ok(session) => {
                    account.sign_in(session);
                    reset_password.set(String::new());
                    password.set(String::new());
                    login.set(LoginState::Idle);
                    reset.set(ResetState::Idle);
                    route.set(Route::Tabs);
                }
                Err(code) => reset.set(ResetState::Failed(code)),
            }
        });
    });
    let reset_back = Callback::new(move |_| match reset_step.get_untracked() {
        ResetStep::Identifier => route.set(Route::LogIn),
        _ => {
            reset.set(ResetState::Idle);
            reset_step.set(ResetStep::Identifier);
        }
    });

    // Create an account (P0.11)
    let name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let new_password = RwSignal::new(String::new());
    let signup = RwSignal::new(SignupState::Idle);
    let submit_signup = Callback::new(move |(n, e, p): (String, String, String)| {
        signup.set(SignupState::Busy);
        let lang = ui.lang.get_untracked();
        leptos::task::spawn_local(async move {
            match create_account::attempt(n, e, p, lang).await {
                SignupOutcome::Stay(state) => signup.set(state),
                SignupOutcome::Verify(email) => {
                    signup.set(SignupState::Idle);
                    open_verify(email);
                }
                SignupOutcome::Error(code) => signup.set(SignupState::Failed(code)),
            }
        });
    });

    let verify_email_now = move || match route.get_untracked() {
        Route::Verify(e) => e,
        _ => String::new(),
    };
    let submit_code = Callback::new(move |c: String| {
        verify.set(VerifyState::Busy);
        let email = verify_email_now();
        leptos::task::spawn_local(async move {
            let change = email_change.get_untracked();
            match verify_email::attempt(email.clone(), c, sent_at.get_untracked(), change).await {
                // A new email from Edit profile: back there, saved.
                VerifyOutcome::Verified(session) if change => {
                    account.sign_in(*session);
                    verify.set(VerifyState::Idle);
                    email_change.set(false);
                    if let Some(form) = edit_form.get_untracked() {
                        form.saved_email.set(email);
                        form.mark_saved();
                    }
                    edit_state.set(EditState::Saved);
                    route.set(Route::EditProfile);
                }
                // Signed in; the profile questions come next (P0.13).
                VerifyOutcome::Verified(session) => {
                    account.sign_in(*session);
                    new_password.set(String::new());
                    verify.set(VerifyState::Idle);
                    open_profile();
                }
                VerifyOutcome::Stay(state) => verify.set(state),
                other => verify.set(VerifyState::Failed(match other {
                    VerifyOutcome::Error(code) => code,
                    _ => wameedh_core::ErrorCode::D500,
                })),
            }
        });
    });
    let resend_code = Callback::new(move |_| {
        let email = verify_email_now();
        leptos::task::spawn_local(async move {
            if verify_email::resend(email, email_change.get_untracked()).await {
                let now = js_sys::Date::now();
                sent_at.set(now);
                resend_at.set(now + verify_email::RESEND_WAIT_MS);
                resent.set(true);
                verify.set(VerifyState::Idle);
            }
        });
    });
    let to_tabs = Callback::new(move |_| route.set(Route::Tabs));
    // P0.20 Settings: phone opens it full screen from Me; PC from the sidebar.
    let open_settings = Callback::new(move |_| {
        if pc.get_untracked() {
            pc_section.set("settings");
        } else {
            route.set(Route::Settings);
        }
    });
    // P0.20 Log out: out at once, Undo for 6 seconds; Settings stays where it is.
    let sign_out = Callback::new(move |_| account.log_out_with_undo());
    let undo_log_out = Callback::new(move |_| account.undo_log_out());
    // Manage on PC: only the tools these powers open; the app admin sees all five.
    // P1.10 Manage: read each time the tab shows; the last copy stays on the device per account.
    use crate::screens::manage::ManageState;
    let mg_state = RwSignal::new(ManageState::Loading);
    let mg_loaded_at = RwSignal::new(None::<String>);
    let load_mg = move || {
        leptos::task::spawn_local(async move {
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.manage.{}", s.user.id);
            let store = window().local_storage().ok().flatten();
            let got = match crate::session::supa() {
                Some(supa) => supa.manage_today(&s).await,
                None => Err(wameedh_core::ErrorCode::D503),
            };
            if !account
                .session
                .with_untracked(|n| n.as_ref().is_some_and(|n| n.user.id == s.user.id))
            {
                return;
            }
            match got {
                Ok(m) => {
                    if let (Some(st), Ok(j)) = (&store, serde_json::to_string(&m)) {
                        let d = js_sys::Date::new_0();
                        let _ = st.set_item(&key, &j);
                        let _ = st.set_item(
                            &format!("{key}.at"),
                            &format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
                        );
                    }
                    mg_state.set(ManageState::Ready(Box::new(m)));
                }
                Err(code) => {
                    let saved = store.as_ref().and_then(|st| {
                        let m = st.get_item(&key).ok().flatten()?;
                        let m = serde_json::from_str::<wameedh_supa::workshops::ManageToday>(&m)
                            .ok()?;
                        Some((m, st.get_item(&format!("{key}.at")).ok().flatten()))
                    });
                    match saved {
                        Some((m, at)) if code == wameedh_core::ErrorCode::D503 => {
                            mg_loaded_at.set(at);
                            mg_state.set(ManageState::Ready(Box::new(m)));
                        }
                        _ => mg_state.set(ManageState::Error(code.as_str().into())),
                    }
                }
            }
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            mg_state.set(ManageState::Loading);
        }
        if tab.get() == TabId::Manage && phone_tool.get().is_none() && !pc.get() && who.is_some() {
            load_mg();
        }
        who
    });
    let manage_tools =
        Signal::derive(move || crate::screens::shell::Tool::for_powers(&account.powers.get()));
    // P0.21 Delete account: the server deletes the sign-in; this device then forgets it
    // and keeps showing "Your account is deleted" until Close the app.
    let delete_state = RwSignal::new(DeleteState::Full);
    let delete_sent_to = RwSignal::new(String::new());
    let delete_expected = Signal::derive(move || {
        account
            .profile
            .get()
            .and_then(|p| p.username)
            .filter(|u| !u.is_empty())
            .or_else(|| account.session.get().and_then(|s| s.user.email))
            .unwrap_or_default()
    });
    let has_username = Signal::derive(move || {
        account
            .profile
            .get()
            .and_then(|p| p.username)
            .is_some_and(|u| !u.is_empty())
    });
    let delete_send = Callback::new(move |typed: String| {
        use wameedh_supa::account::DeleteRefused;
        let (Some(supa), Some(session)) = (crate::session::supa(), account.session.get_untracked())
        else {
            delete_state.set(DeleteState::NotSent(wameedh_core::ErrorCode::A401));
            return;
        };
        let lang = ui.lang.get_untracked().tag();
        leptos::task::spawn_local(async move {
            delete_state.set(match supa.send_delete_code(&session, &typed, lang).await {
                Ok(to) => {
                    delete_sent_to.set(to);
                    DeleteState::Code
                }
                // A code went out less than a minute ago: it still works.
                Err(DeleteRefused::TooMany) => DeleteState::Code,
                Err(DeleteRefused::Failed(code)) => DeleteState::NotSent(code),
                Err(_) => DeleteState::NotSent(wameedh_core::ErrorCode::D500),
            });
        });
    });
    let delete_now = Callback::new(move |(typed, code): (String, String)| {
        use wameedh_supa::account::DeleteRefused;
        let (Some(supa), Some(session)) = (crate::session::supa(), account.session.get_untracked())
        else {
            delete_state.set(DeleteState::Error(wameedh_core::ErrorCode::A401));
            return;
        };
        let lang = ui.lang.get_untracked().tag();
        leptos::task::spawn_local(async move {
            match supa.delete_account(&session, &typed, &code, lang).await {
                Ok(emailed) => {
                    delete_state.set(DeleteState::Deleted(emailed));
                    account.sign_out();
                }
                Err(DeleteRefused::Wrong) => delete_state.set(DeleteState::Wrong),
                Err(DeleteRefused::Expired) => delete_state.set(DeleteState::Expired),
                Err(DeleteRefused::TooMany) => delete_state.set(DeleteState::TooMany),
                Err(DeleteRefused::Failed(code)) => delete_state.set(DeleteState::Error(code)),
            }
        });
    });
    let close_app = Callback::new(move |_| {
        if is_web() {
            delete_state.set(DeleteState::Full);
            tab.set(TabId::Me);
            pc_section.set("me");
            route.set(Route::Tabs);
        } else {
            quit_app();
        }
    });
    let delete_screen = move || {
        view! {
            <DeleteAccount state=delete_state sent_to=delete_sent_to expected=delete_expected
                has_username=has_username
                on_back=Callback::new(move |_| {
                    delete_state.set(DeleteState::Full);
                    route.set(if pc.get_untracked() { Route::Tabs } else { Route::Settings })
                })
                on_send=delete_send on_delete=delete_now on_close=close_app />
        }
    };
    let settings = move || {
        use crate::screens::settings::Settings;
        view! {
            <Settings signed_in=Signal::derive(move || account.signed_in()) offline=offline logged_out=Signal::derive(move || account.logging_out.with(Option::is_some)) on_undo=undo_log_out on_back=to_me on_terms=Callback::new(move |_| route.set(Route::Terms))
                on_github=link_github on_sign_out=sign_out
                on_delete=Callback::new(move |_| route.set(Route::DeleteAccount))
                app_admin=Signal::derive(move || account.powers.with(|p| p.app_admin))
                on_fonts=open_fonts
                media_settings=Signal::derive(move || account.powers.with(|p| p.sees("media_settings")))
                on_limits=open_ul />
        }
    };
    // From the code screen: sign-up goes back to Create an account, an email change to
    // Edit profile.
    let back_from_code = Callback::new(move |_| {
        if email_change.get_untracked() {
            email_change.set(false);
            route.set(Route::EditProfile);
        } else {
            route.set(Route::CreateAccount);
        }
    });
    let to_log_in = Callback::new(move |_| route.set(Route::LogIn));
    let to_create = Callback::new(move |_| route.set(Route::CreateAccount));

    let me = move |phone: bool| {
        // In iOS Safari, Me starts with the Add to Home Screen card (P0.07).
        let card = phone && crate::screens::shell::needs_home_screen();
        view! {
            <Me phone=phone inbox=0u32 on_inbox=nothing on_log_in=to_log_in on_create=to_create
                on_finish=Callback::new(move |_| open_profile()) on_edit=edit_from_me on_settings=open_settings offline=offline
                on_tickets=open_tickets on_card=Callback::new(move |_| route.set(Route::MemberCard))>
                {card.then(|| view! { <crate::screens::shell::HomeScreenCard /> })}
            </Me>
        }
    };

    // The web version's addresses (23 Dec): what is open has its own, and an address opens
    // what it names. The installed apps have none to show.
    use crate::addresses::Place;
    let web = is_web();
    let address = move || window().location().pathname().unwrap_or_default();
    // An address waiting for its account, its powers or Media's albums.
    let wanted = RwSignal::new(None::<Place>);
    let lost = RwSignal::new(false);
    // What is open now; none while it isn't known yet, and the address stays.
    let here = Memo::new(move |_| {
        if lost.get() || wanted.with(Option::is_some) {
            return None;
        }
        Some(match route.get() {
            Route::LogIn => Place::LogIn,
            Route::CreateAccount | Route::Verify(_) => Place::CreateAccount,
            Route::Forgot => Place::Forgot,
            Route::Profile | Route::EditProfile => Place::EditMe,
            Route::Settings => Place::Section("settings"),
            Route::Terms => Place::Terms,
            Route::DeleteAccount => Place::DeleteAccount,
            Route::MemberCard => Place::Card,
            Route::Tickets => Place::Tickets,
            Route::Search => Place::Search,
            Route::Tabs => {
                let on_pc = pc.get();
                let key = if on_pc {
                    pc_section.get()
                } else {
                    match (tab.get(), phone_tool.get()) {
                        (TabId::Manage, Some(t)) => t.key(),
                        (TabId::Manage, None) => "manage",
                        (TabId::Workshops, _) => "workshops",
                        (TabId::Projects, _) => "projects",
                        (TabId::Club, _) => "club",
                        (TabId::Me, _) => "me",
                    }
                };
                if let Some(id) = profile_open.get().filter(|_| !on_pc || key == "club") {
                    return Some(Place::Profile(id));
                }
                match key {
                    "workshops" => match (wpg_open.get(), wpg_state.get()) {
                        (None, _) => Place::Section(key),
                        (Some(_), WpgState::Loading) => return None,
                        (Some(id), WpgState::Ready(p)) => Place::Workshop(p.slug.unwrap_or(id)),
                        (Some(id), _) => Place::Workshop(id),
                    },
                    "people" => person_open.get().map_or(Place::Section(key), Place::Person),
                    "workshop-management" => we_open
                        .get()
                        .map(|(id, _)| Place::Draft(id))
                        .or_else(|| wm_archive.get().then_some(Place::WorkshopArchive))
                        .unwrap_or(Place::Section(key)),
                    "media" => {
                        if mu_open.get() {
                            Place::Upload
                        } else if rv_open.with(Option::is_some) {
                            Place::Review
                        } else if let Some(id) = pi.open.get() {
                            Place::Picture(id)
                        } else if md_view.get() == MediaView::All {
                            Place::AllPictures
                        } else if md_view.get() == MediaView::Hidden {
                            Place::HiddenPictures
                        } else {
                            md_open
                                .get()
                                .map_or(Place::Section(key), |a| Place::Album(a.id))
                        }
                    }
                    _ => Place::Section(key),
                }
            }
        })
    });
    // Set while an address opens something: what it changes isn't a new step for Back.
    let arriving = StoredValue::new(true);
    let write_address = move |path: &str, step: bool| {
        if let Ok(h) = window().history() {
            let null = wasm_bindgen::JsValue::NULL;
            let _ = if step {
                h.push_state_with_url(&null, "", Some(path))
            } else {
                h.replace_state_with_url(&null, "", Some(path))
            };
        }
    };
    Effect::new(move |_| {
        let Some(place) = here.get().filter(|_| web) else {
            return;
        };
        let (path, now) = (place.path(), address());
        if path == now {
            return;
        }
        // Media opens on its first album on PC, and the next picture isn't a step either.
        let same = now == "/"
            || now == "/media" && pc.get_untracked()
            || matches!(
                (&place, Place::at(&now)),
                (Place::Picture(_), Some(Place::Picture(_)))
            );
        write_address(&path, !(same || arriving.get_value()));
    });
    let open_section = move |key: &'static str| {
        route.set(Route::Tabs);
        if pc.get_untracked() {
            // Phone's Manage has no page of its own here: the sidebar is it.
            let key = if key == "manage" { "workshops" } else { key };
            if pc_section.get_untracked() != key {
                pc_section.set(key);
            }
            return None;
        }
        let (to, tool) = match key {
            "workshops" => (TabId::Workshops, None),
            "projects" => (TabId::Projects, None),
            "club" => (TabId::Club, None),
            "me" | "inbox" => (TabId::Me, None),
            "settings" => {
                route.set(Route::Settings);
                return None;
            }
            _ => (
                TabId::Manage,
                Tool::ALL.into_iter().find(|t| t.key() == key),
            ),
        };
        if tab.get_untracked() != to {
            tab.set(to);
        }
        if tool.is_none() && phone_tool.get_untracked().is_some() {
            phone_tool.set(None);
        }
        tool
    };
    let open_place = move |place: Place| {
        arriving.set_value(true);
        let section = match &place {
            Place::Section(key) => key,
            Place::Workshop(_) => "workshops",
            Place::Profile(_) => "club",
            p => p.tool().map_or("me", Tool::key),
        };
        let routed = match &place {
            Place::LogIn => Some(Route::LogIn),
            Place::CreateAccount => Some(Route::CreateAccount),
            Place::Forgot => Some(Route::Forgot),
            Place::Terms => Some(Route::Terms),
            Place::Card => Some(Route::MemberCard),
            Place::DeleteAccount => Some(Route::DeleteAccount),
            _ => None,
        };
        match (&place, routed) {
            (Place::Search, _) => open_search.run(()),
            (_, Some(r)) => route.set(r),
            _ => {
                let tool = open_section(section);
                // Choosing a section closes what was open in it, a moment later: then the
                // place itself opens.
                set_timeout(
                    move || {
                        if tool.is_some() && phone_tool.get_untracked() != tool {
                            phone_tool.set(tool);
                        }
                        set_timeout(
                            move || {
                                if !matches!(place, Place::Workshop(_)) {
                                    wpg_open.set(None);
                                }
                                if !matches!(place, Place::Profile(_)) {
                                    profile_open.set(None);
                                }
                                if !matches!(place, Place::Person(_)) {
                                    person_open.set(None);
                                }
                                if !matches!(place, Place::Draft(_)) {
                                    we_open.set(None);
                                    wm_archive.set(place == Place::WorkshopArchive);
                                }
                                if place.tool() == Some(Tool::Media) {
                                    mu_open.set(place == Place::Upload);
                                    rv_open.set(None);
                                    if !matches!(place, Place::Picture(_)) {
                                        pi.open.set(None);
                                    }
                                    md_view.set(match place {
                                        Place::AllPictures => MediaView::All,
                                        Place::HiddenPictures => MediaView::Hidden,
                                        // Coming from All to one of its pictures keeps All behind it.
                                        Place::Picture(_) => md_view.get_untracked(),
                                        _ => MediaView::Albums,
                                    });
                                    if place == Place::Section("media") && !pc.get_untracked() {
                                        md_open.set(None);
                                    }
                                }
                                match place {
                                    Place::Workshop(w)
                                        if wpg_open.get_untracked().as_ref() != Some(&w) =>
                                    {
                                        wpg_from_week.run(w)
                                    }
                                    Place::Profile(id) => open_public.run(id),
                                    Place::Person(id) => open_person.run(id),
                                    Place::Draft(id) => open_editor(id, String::new()),
                                    Place::Tickets => open_tickets.run(()),
                                    Place::EditMe => open_edit(),
                                    Place::Upload => open_mu.run(()),
                                    Place::Review => open_rv(None, None),
                                    Place::Picture(id) => show_pi.run(id),
                                    Place::Album(id) => wanted.set(Some(Place::Album(id))),
                                    _ => {}
                                }
                            },
                            std::time::Duration::ZERO,
                        );
                    },
                    std::time::Duration::ZERO,
                );
            }
        }
        set_timeout(
            move || arriving.set_value(false),
            std::time::Duration::from_millis(300),
        );
    };
    let go_to = move |path: &str| {
        lost.set(false);
        wanted.set(None);
        match Place::at(path) {
            None => lost.set(true),
            Some(p) if p.needs_account() => wanted.set(Some(p)),
            Some(p) => open_place(p),
        }
    };
    // A wanted place opens once its account and its power are known; an album, once Media
    // knows it.
    Effect::new(move |_| {
        let Some(place) = wanted.get() else {
            return;
        };
        if !account.signed_in() {
            if !matches!(
                route.get(),
                Route::LogIn | Route::CreateAccount | Route::Forgot | Route::Verify(_)
            ) {
                route.set(Route::LogIn);
            }
            return;
        }
        if let Some(tool) = place.tool()
            && !manage_tools.with(|l| l.contains(&tool))
        {
            if account.powers_read.get() {
                wanted.set(None);
                lost.set(true);
            }
            return;
        }
        let in_media = pc_section.get() == "media" || phone_tool.get() == Some(Tool::Media);
        match (&place, md_state.get()) {
            (Place::Album(id), MediaState::Ready(h)) if in_media => {
                let card = h.albums.iter().find(|a| a.id == *id).cloned();
                arriving.set_value(true);
                wanted.set(None);
                match card {
                    Some(c) => md_pick.run(c),
                    None => lost.set(true),
                }
                set_timeout(
                    move || arriving.set_value(false),
                    std::time::Duration::from_millis(300),
                );
            }
            (Place::Album(_), MediaState::Error(_)) if in_media => wanted.set(None),
            (Place::Album(_), _) if in_media => {}
            (Place::Album(_), _) => {
                if let Some(tool) = open_section("media") {
                    set_timeout(
                        move || phone_tool.set(Some(tool)),
                        std::time::Duration::ZERO,
                    );
                }
            }
            _ => {
                wanted.set(None);
                open_place(place);
            }
        }
    });
    // Leaving Log in without logging in gives up on the address.
    Effect::new(move |was: Option<bool>| {
        let logging = route.with(|r| {
            matches!(
                r,
                Route::LogIn | Route::CreateAccount | Route::Forgot | Route::Verify(_)
            )
        });
        if was == Some(true) && !logging && !account.signed_in() {
            wanted.set(None);
        }
        logging
    });
    if web {
        let first = address();
        // An old profile link.
        let old = window()
            .location()
            .hash()
            .ok()
            .and_then(|h| h.strip_prefix("#/u/").map(|id| format!("/u/{id}")));
        let coming_back = start_on_me || tab.get_untracked() != TabId::Workshops;
        match old {
            Some(path) => {
                write_address(&path, false);
                go_to(&path);
            }
            None if first != "/" && !coming_back => go_to(&first),
            None => {
                set_timeout(
                    move || arriving.set_value(false),
                    std::time::Duration::from_millis(300),
                );
            }
        }
        let back = window_event_listener(leptos::ev::popstate, move |_| go_to(&address()));
        on_cleanup(move || back.remove());
    }
    // "Go back" from an address where nothing is: the workshops.
    let found_again = Callback::new(move |_| {
        lost.set(false);
        write_address("/workshops", false);
        open_place(Place::Section("workshops"));
    });

    // P0.22 over everything: Understood marks the suspension read (R12); Log in and
    // Sign in with another account open Log in.
    let standing_done = Callback::new(move |_| {
        let Some(st) = account.standing.get_untracked() else {
            return;
        };
        account.standing.set(None);
        match st {
            Standing::Suspended(x) => {
                if let (Some(supa), Some(s)) =
                    (crate::session::supa(), account.session.get_untracked())
                {
                    leptos::task::spawn_local(async move {
                        let _ = supa.suspension_seen(&s, &x.id).await;
                    });
                }
            }
            _ => route.set(Route::LogIn),
        }
    });

    view! {
        <MediaExport ex=ex on_start=ex_start />
            {move || account.standing.get().map(|st| view! {
                <StandingScreen standing=st pc=pc on_done=standing_done />
            })}
            {move || lost.get().then(|| view! { <NotFound on_back=found_again /> })}
            {move || (account.standing.with(Option::is_none) && !lost.get()).then(|| match route.get() {
                Route::LogIn => view! {
                    <LogIn ident=ident password=password state=login offline=offline
                        on_submit=submit_login on_back=to_tabs on_forgot=open_forgot on_create=to_create />
                }.into_any(),
                Route::Forgot => view! {
                    <ForgotPassword step=reset_step state=reset ident=ident code=reset_code
                        password=reset_password resend_at=reset_wait offline=offline
                        on_send=send_reset on_check=check_reset on_save=save_reset on_back=reset_back />
                }.into_any(),
                Route::CreateAccount => view! {
                    <CreateAccount name=name email=email password=new_password state=signup offline=offline
                        on_submit=submit_signup on_back=to_tabs on_log_in=to_log_in />
                }.into_any(),
                Route::Verify(email) => view! {
                    <VerifyEmail email=email code=code state=verify resent=resent resend_at=resend_at
                        offline=offline on_verify=submit_code on_resend=resend_code
                        on_change_email=back_from_code on_back=back_from_code />
                }.into_any(),
                Route::Profile => view! {
                    {move || fields.get().map(|list| view! {
                        <CompleteProfile fields=list photo=photo state=saving purpose=Purpose::Profile
                            offline=offline on_save=save_profile on_later=to_tabs on_photo=send_photo />
                    })}
                }.into_any(),
                Route::EditProfile => {
                    let screen = move || edit_form.get().map(|form| view! {
                        <EditProfile form=form photo=photo state=edit_state linked=linked offline=offline
                            on_save=save_edit on_back=to_me on_link_github=link_github on_photo=send_photo />
                    });
                    view! {
                        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen}</div> }>
                            <PcShell expanded=sidebar tools=manage_tools selected=pc_section>{screen}</PcShell>
                        </Show>
                    }.into_any()
                }
                Route::MemberCard => view! {
                    <crate::screens::member_card::MemberCardScreen offline=offline
                        on_back=Callback::new(move |_| route.set(Route::Tabs)) />
                }.into_any(),
                Route::Search => {
                    let screen = move |phone: bool| view! {
                        <Search form=search phone=phone offline=offline on_open=open_found
                            on_retry=Callback::new(move |_| ask_search(0)) on_back=to_tabs focus=true />
                    };
                    view! {
                        <Show when=move || pc.get() fallback=move || screen(true)>
                            <PcShell expanded=sidebar tools=manage_tools selected=pc_section pages=palette_pages>{screen(false)}</PcShell>
                        </Show>
                    }.into_any()
                }
                Route::Tickets => {
                    let screen = move |phone: bool| view! {
                        <crate::screens::tickets::Tickets open=ticket_open phone=phone offline=offline
                            direct=ticket_direct on_back=to_tabs
                            on_week=Callback::new(move |_| {
                                tab.set(TabId::Workshops);
                                pc_section.set("workshops");
                                route.set(Route::Tabs);
                            }) />
                    };
                    view! {
                        <Show when=move || pc.get() fallback=move || screen(true)>
                            <PcShell expanded=sidebar tools=manage_tools selected=pc_section>{screen(false)}</PcShell>
                        </Show>
                    }.into_any()
                }
                Route::Settings => view! {
                    <Show when=move || pc.get() fallback=move || view! {
                        <Show when=move || ul_open.get()>{ul_screen(true, false)}</Show>
                        <Show when=move || !fonts_open.get() && !ul_open.get()>
                            <div class="settings-phone">{settings()}</div>
                        </Show>
                        <Show when=move || fonts_open.get()>
                            <Fonts settings=fonts_settings.into() state=fonts_state phone=true
                                on_upload=fonts_upload on_apply=fonts_apply on_reset=fonts_reset
                                on_back=Callback::new(move |_| fonts_open.set(false)) />
                        </Show>
                    }>
                        <PcShell expanded=sidebar tools=manage_tools selected=pc_section>{settings()}</PcShell>
                    </Show>
                }.into_any(),
                Route::DeleteAccount => view! {
                    <Show when=move || pc.get() fallback=move || view! { <div class="delete-phone">{delete_screen()}</div> }>
                        <PcShell expanded=sidebar tools=manage_tools selected=pc_section>{delete_screen()}</PcShell>
                    </Show>
                }.into_any(),
                Route::Terms => view! {
                    <NotFound on_back=Callback::new(move |_| {
                        route.set(if pc.get_untracked() { Route::Tabs } else { Route::Settings })
                    }) />
                }.into_any(),
                Route::Tabs => view! {
                    <Show when=move || pc.get() fallback=move || view! {
                        <Show when=move || giving.get().is_none()
                            fallback=move || view! { <div class="edit-phone">{move || give_screen(true)}</div> }>
                        <Show when=move || !handover_open.get() || past_open.get()
                            fallback=move || view! { <div class="edit-phone">{handover_screen(true)}</div> }>
                        <Show when=move || !past_open.get()
                            fallback=move || view! { <div class="edit-phone">{past_screen(true)}</div> }>
                        <Show when=move || notify_to.with(Option::is_none)
                            fallback=move || view! { <div class="edit-phone">{notify_screen(true)}</div> }>
                        <Show when=move || person_open.get().is_none()
                            fallback=move || view! { <div class="edit-phone">{person_screen(true)}</div> }>
                        <Show when=move || profile_open.get().is_none()
                            fallback=move || view! { <div class="edit-phone">{profile_screen(true)}</div> }>
                        <Show when=move || !(pi.open.with(Option::is_some) && rv_open.with(Option::is_none) && !mu_open.get() && phone_tool.get() == Some(Tool::Media))
                        fallback=move || view! { <div class="edit-phone">{pi_screen(true)}</div> }>
                        <Show when=move || !(rv_open.with(Option::is_some) && phone_tool.get() == Some(Tool::Media))
                        fallback=move || view! { <div class="edit-phone">{rv_screen(true)}</div> }>
                        <Show when=move || !(mu_open.get() && phone_tool.get() == Some(Tool::Media))
                        fallback=move || view! { <div class="edit-phone">{mu_screen(true)}</div> }>
                    <Show when=move || !md_phone_open.get()
                            fallback=move || view! { <div class="edit-phone">
                                <Show when=move || ms.open.get() fallback=move || md_one(true)>
                                    <SearchPage search=ms today=wh_today.iso() thumbs=md_thumbs on_open=ms_open on_retry=ms_retry />
                                </Show>
                            </div> }>
                            <PhoneShell who=who selected=tab
                                bare=Signal::derive(move || tab.get() == TabId::Me || phone_tool.get().is_some())
                                inbox=0u32 offline=false on_inbox=nothing on_search=open_search>
                                <Show when=move || tab.get() == TabId::Workshops>{workshops_home(true)}</Show>
                                <Show when=move || tab.get() == TabId::Me>{me(true)}</Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get().is_none()>
                                    <crate::screens::manage::Manage tools=manage_tools state=mg_state offline=offline
                                        loaded_at=mg_loaded_at on_retry=Callback::new(move |_| load_mg())
                                        on_workshop=Callback::new(move |id: String| {
                                            tab.set(TabId::Workshops);
                                            wpg_from_week.run(id);
                                        })
                                        on_draft=Callback::new(move |d: wameedh_supa::workshops::Draft| {
                                            phone_tool.set(Some(Tool::WorkshopManagement));
                                            open_editor(d.id, d.name);
                                        })
                                        on_ticket=Callback::new(move |k: wameedh_supa::workshops::MyTicket| {
                                            phone_tool.set(Some(Tool::WorkshopManagement));
                                            open_editor(k.workshop, k.name);
                                            if let Some(p) = crate::screens::workshop_editor::opening(&k.part) {
                                                we_part.set(Some(p));
                                            }
                                        })
                                        on_tool=Callback::new(move |t: Tool| {
                                            // People, the Audit log, Workshop management and Media are built; the other tools open
                                            // with their phases.
                                            if matches!(t, Tool::People | Tool::AuditLog | Tool::WorkshopManagement | Tool::Media) {
                                                phone_tool.set(Some(t));
                                            }
                                        }) />
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && !titles_open.get() && !powers_open.get() && !grant_open.get() && !pq_open.get()>
                                    {people_screen(true)}
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && pq_open.get() && pq_editing.with(Option::is_none)>
                                    <ProfileQuestions state=pq_state list=pq_list phone=true failed=pq_failed
                                        on_reorder=pq_reorder on_delete=pq_delete on_add=pq_add on_edit=pq_edit
                                        on_retry=Callback::new(move |_| load_pq())
                                        on_back=Callback::new(move |_| pq_open.set(false)) />
                                </Show>
                                {move || (tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && pq_open.get()).then(|| pq_editing.get()).flatten().map(|e| view! {
                                    <QuestionEditor editing=e state=qe_state phone=true
                                        on_save=qe_save on_remove=qe_remove
                                        on_back=Callback::new(move |_| pq_editing.set(None)) />
                                })}
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && titles_open.get()>
                                    <Titles state=titles_state catalogue=catalogue open=title_open save=title_save phone=true
                                        on_save=save_title on_delete=delete_title
                                        on_retry=Callback::new(move |_| { titles_state.set(TitlesState::Loading); load_titles() })
                                        on_back=Callback::new(move |_| titles_open.set(false)) />
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && powers_open.get()>
                                    <PowersList state=powers_state catalogue=catalogue phone=true
                                        on_retry=Callback::new(move |_| load_powers())
                                        on_back=Callback::new(move |_| powers_open.set(false)) />
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::People) && grant_open.get()>
                                    <GrantRight state=grant_state people=grant_people failed=grant_failed phone=true
                                        on_add=Callback::new(move |id| change_grant(true, id))
                                        on_take_back=Callback::new(move |id| change_grant(false, id))
                                        on_retry=Callback::new(move |_| { grant_state.set(GrantState::Loading); load_grant() })
                                        on_back=Callback::new(move |_| grant_open.set(false)) />
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::WorkshopManagement)>
                                    {wm_screen(true)}
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::Media)>
                                    <Show when=move || np_open.get() fallback=move || view! {
                                        <Show when=move || md_limits.get() fallback=move || view! {
                                            <Show when=move || gn_open.get() fallback=move || md_home(true)>{gn_screen(true)}</Show>
                                        }>{ul_screen(true, true)}</Show>
                                    }>{np_screen(true)}</Show>
                                </Show>
                                <Show when=move || tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::AuditLog)>
                                    <AuditLog state=audit_state catalogue=catalogue phone=true
                                        on_retry=Callback::new(move |_| load_audit())
                                        on_back=Callback::new(move |_| phone_tool.set(None)) />
                                </Show>
                            </PhoneShell>
                    </Show>
                    </Show>
                    </Show>
                        </Show>
                        </Show>
                        </Show>
                        </Show>
                        </Show>
                        </Show>
                        </Show>
                    }>
                        <PcShell expanded=sidebar tools=manage_tools selected=pc_section pages=palette_pages>
                            <Show when=move || pc_section.get() == "workshops">{workshops_home(false)}</Show>
                            <Show when=move || pc_section.get() == "me">{me(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && grant_open.get()>
                                <GrantRight state=grant_state people=grant_people failed=grant_failed phone=false
                                    on_add=Callback::new(move |id| change_grant(true, id))
                                    on_take_back=Callback::new(move |id| change_grant(false, id))
                                    on_retry=Callback::new(move |_| { grant_state.set(GrantState::Loading); load_grant() })
                                    on_back=Callback::new(move |_| grant_open.set(false)) />
                            </Show>
                            <Show when=move || pc_section.get() == "people" && titles_open.get()>
                                <Titles state=titles_state catalogue=catalogue open=title_open save=title_save phone=false
                                    on_save=save_title on_delete=delete_title
                                    on_retry=Callback::new(move |_| { titles_state.set(TitlesState::Loading); load_titles() })
                                    on_back=Callback::new(move |_| titles_open.set(false)) />
                            </Show>
                            <Show when=move || pc_section.get() == "workshop-management">{wm_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "media" && mu_open.get()>{mu_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "media" && rv_open.with(Option::is_some) && !mu_open.get()>{rv_screen(false)}</Show>
                        <Show when=move || pc_section.get() == "media" && pi.open.with(Option::is_some) && !mu_open.get() && rv_open.with(Option::is_none)>{pi_screen(false)}</Show>
                        <Show when=move || pc_section.get() == "media" && !mu_open.get() && rv_open.with(Option::is_none) && pi.open.with(Option::is_none)>
                                <Show when=move || np_open.get() fallback=move || view! {
                                    <Show when=move || md_limits.get() fallback=move || view! {
                                        <Show when=move || gn_open.get() fallback=move || view! {
                                            <div class="md">
                                                {md_home(false)}
                                                <Show when=move || ms.terms.with(Vec::is_empty) fallback=move || view! {
                                                    <PictureResults search=ms phone=false thumbs=md_thumbs on_open=ms_open on_retry=ms_retry />
                                                }>
                                                {move || match md_view.get() {
                                                    MediaView::All => al_screen(false).into_any(),
                                                    MediaView::Hidden => hd_screen(false).into_any(),
                                                    MediaView::Albums => view! {
                                                        <Show when=move || md_open.with(Option::is_some)>{md_one(false)}</Show>
                                                    }.into_any(),
                                                }}
                                                </Show>
                                            </div>
                                        }>{gn_screen(false)}</Show>
    }>{ul_screen(false, true)}</Show>
    }>{np_screen(false)}</Show>
                            </Show>
                            <Show when=move || pc_section.get() == "audit">
                                <AuditLog state=audit_state catalogue=catalogue phone=false
                                    on_retry=Callback::new(move |_| load_audit())
                                    on_back=Callback::new(move |_| pc_section.set("settings")) />
                            </Show>
                            <Show when=move || pc_section.get() == "people" && powers_open.get()>
                                <PowersList state=powers_state catalogue=catalogue phone=false
                                    on_retry=Callback::new(move |_| load_powers())
                                    on_back=Callback::new(move |_| powers_open.set(false)) />
                            </Show>
                            <Show when=move || pc_section.get() == "club" && boards_open.get() && profile_open.get().is_none()>
                                <PastBoards state=boards_state phone=false
                                    today={ let d = js_sys::Date::new_0(); (d.get_full_year() as i32, d.get_month() + 1) }
                                    on_retry=Callback::new(move |_| load_boards()) on_open=open_public
                                    on_back=Callback::new(move |_| boards_open.set(false)) />
                            </Show>
                            <Show when=move || pc_section.get() == "club" && profile_open.get().is_some()>
                                {profile_screen(false)}
                            </Show>
                            <Show when=move || pc_section.get() == "people" && pq_open.get() && pq_editing.with(Option::is_none)>
                                <ProfileQuestions state=pq_state list=pq_list phone=false failed=pq_failed
                                    on_reorder=pq_reorder on_delete=pq_delete on_add=pq_add on_edit=pq_edit
                                    on_retry=Callback::new(move |_| load_pq())
                                    on_back=Callback::new(move |_| pq_open.set(false)) />
                            </Show>
                            {move || (pc_section.get() == "people" && pq_open.get()).then(|| pq_editing.get()).flatten().map(|e| view! {
                                <QuestionEditor editing=e state=qe_state phone=false
                                    on_save=qe_save on_remove=qe_remove
                                    on_back=Callback::new(move |_| pq_editing.set(None)) />
                            })}
                            <Show when=move || pc_section.get() == "settings" && fonts_open.get()>
                                <Fonts settings=fonts_settings.into() state=fonts_state phone=false
                                    on_upload=fonts_upload on_apply=fonts_apply on_reset=fonts_reset
                                    on_back=Callback::new(move |_| fonts_open.set(false)) />
                            </Show>
                            <Show when=move || pc_section.get() == "settings" && ul_open.get()>{ul_screen(false, false)}</Show>
                            <Show when=move || pc_section.get() == "settings" && !fonts_open.get() && !ul_open.get()>{settings()}</Show>
                            <Show when=move || pc_section.get() == "people" && !powers_open.get() && !titles_open.get() && !grant_open.get() && !pq_open.get() && giving.get().is_none() && person_open.get().is_none() && !past_open.get() && !handover_open.get()>{people_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && handover_open.get() && !past_open.get() && person_open.get().is_none() && giving.get().is_none()>{handover_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && past_open.get() && person_open.get().is_none() && giving.get().is_none()>{past_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && !powers_open.get() && !titles_open.get() && !grant_open.get() && giving.get().is_none() && person_open.get().is_some() && (notify_to.with(Option::is_none) || notify_dialog.get())>{person_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && notify_to.with(Option::is_some) && !notify_dialog.get()>{notify_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "people" && !powers_open.get() && !titles_open.get() && !grant_open.get() && giving.get().is_some()>{move || give_screen(false)}</Show>
                        </PcShell>
                    </Show>
                }.into_any(),
            })}
        }
}

/// Ends the Tauri app (the `quit` command in src-tauri), for P0.21 Close the app.
fn quit_app() {
    let w = window();
    if let Ok(internals) = js_sys::Reflect::get(&w, &"__TAURI_INTERNALS__".into())
        && let Ok(invoke) = js_sys::Reflect::get(&internals, &"invoke".into())
        && let Ok(invoke) = wasm_bindgen::JsCast::dyn_into::<js_sys::Function>(invoke)
    {
        let _ = invoke.call1(&internals, &"quit".into());
    }
}
