//! The app root: language, direction and theme on `<html>`, then the screens.
//! Screens are built one by one from the Figma frames (docs/build-ledger.md). After
//! the launch flash and first opening, the root shows the phone shell (P0.04), or the
//! PC shell (P0.05) from 840 wide.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::prefs::{self, Theme};
use crate::screens::first_opening::FirstOpening;
use crate::screens::launch::Launch;
use crate::screens::not_found::NotFound;
use crate::screens::shell::{PcShell, PhoneShell, TabId, Who, use_pc, use_sidebar};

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
    let account = crate::session::provide_account();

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
    // address: #profile-{full,partly,taken,phonetaken,phoneformat,apply,end,saving,notsaved,offline,photo,uploading,big,type,failed,live}[-ar|-fr][-day][-phone] | P0.13 Complete your profile | Figma's sample answers for each state; `end` opens scrolled to the end; `live` reads and saves the signed-in account | lang day phone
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
                    "igee_student" => "true",
                    "level" => "L3",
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
    // address: #me-{visitor,account}[-ar|-fr][-day][-phone] | P0.17 Me | The visitor's Me, or Me signed in with Figma's sample profile; Log in and Create an account open from it | lang day phone
    #[cfg(debug_assertions)]
    if let Some(rest) = window()
        .location()
        .hash()
        .ok()
        .and_then(|h| h.strip_prefix("#me-").map(str::to_string))
    {
        let mut parts = rest.split('-');
        let state = parts.next().unwrap_or("visitor").to_string();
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
        if state == "account" {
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
            account.profile.set(Some(wameedh_supa::Profile {
                full_name: if arabic {
                    "أمينة بلقاسم".into()
                } else {
                    "Amina Belkacem".into()
                },
                username: Some("amina.bk".into()),
            }));
        }
        return view! { <main id="app"><AppShell account=account start_on_me=true /></main> }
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
}

#[component]
fn AppShell(
    account: crate::session::Account,
    /// Debug addresses open straight on Me.
    #[prop(optional)]
    start_on_me: bool,
) -> impl IntoView {
    use crate::screens::complete_profile::{
        self as profile, CompleteProfile, Field, Photo, Purpose, SaveState,
    };
    use crate::screens::create_account::{self, CreateAccount, SignupOutcome, SignupState};
    use crate::screens::forgot_password::{self as forgot, ForgotPassword, ResetState, ResetStep};
    use crate::screens::log_in::{self, LogIn, LoginOutcome, LoginState, offline_signal};
    use crate::screens::me::Me;
    use crate::screens::verify_email::{self, VerifyEmail, VerifyOutcome, VerifyState};

    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let sidebar = use_sidebar();
    let route = RwSignal::new(Route::Tabs);
    let offline = offline_signal();
    let tab = RwSignal::new(if start_on_me {
        TabId::Me
    } else {
        TabId::Workshops
    });
    let pc_section = RwSignal::new(if start_on_me { "me" } else { "workshops" });
    let who = Signal::derive(move || {
        if account.signed_in() {
            Who::Account
        } else {
            Who::Visitor
        }
    });
    let nothing = Callback::new(|_| ());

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
                    verify_email::resend(email.clone()).await;
                    login.set(LoginState::Idle);
                    open_verify(email);
                }
                // The closed-account page (P0.22) and the error page come with their screens.
                other => {
                    web_sys::console::warn_1(&format!("{other:?}").into());
                    login.set(LoginState::Idle);
                }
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
                Err(code) => {
                    web_sys::console::warn_1(&code.as_str().into());
                    reset.set(ResetState::Idle);
                }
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
                Err(code) => {
                    web_sys::console::warn_1(&code.as_str().into());
                    reset.set(ResetState::Idle);
                }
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
                Err(code) => {
                    web_sys::console::warn_1(&code.as_str().into());
                    reset.set(ResetState::Idle);
                }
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
                other => {
                    web_sys::console::warn_1(&format!("{other:?}").into());
                    signup.set(SignupState::Idle);
                }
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
            match verify_email::attempt(email, c, sent_at.get_untracked()).await {
                // Signed in; the profile questions come next (P0.13).
                VerifyOutcome::Verified(session) => {
                    account.sign_in(*session);
                    new_password.set(String::new());
                    verify.set(VerifyState::Idle);
                    open_profile();
                }
                VerifyOutcome::Stay(state) => verify.set(state),
                other => {
                    web_sys::console::warn_1(&format!("{other:?}").into());
                    verify.set(VerifyState::Idle);
                }
            }
        });
    });
    let resend_code = Callback::new(move |_| {
        let email = verify_email_now();
        leptos::task::spawn_local(async move {
            if verify_email::resend(email).await {
                let now = js_sys::Date::now();
                sent_at.set(now);
                resend_at.set(now + verify_email::RESEND_WAIT_MS);
                resent.set(true);
                verify.set(VerifyState::Idle);
            }
        });
    });
    let to_tabs = Callback::new(move |_| route.set(Route::Tabs));
    let to_log_in = Callback::new(move |_| route.set(Route::LogIn));
    let to_create = Callback::new(move |_| route.set(Route::CreateAccount));

    let me = move |phone: bool| {
        // In iOS Safari, Me starts with the Add to Home Screen card (P0.07).
        let card = phone && crate::screens::shell::needs_home_screen();
        view! {
            <Me phone=phone inbox=0u32 on_inbox=nothing on_log_in=to_log_in on_create=to_create>
                {card.then(|| view! { <crate::screens::shell::HomeScreenCard /> })}
            </Me>
        }
    };

    view! {
        {move || match route.get() {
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
                    on_change_email=to_create on_back=to_create />
            }.into_any(),
            Route::Profile => view! {
                {move || fields.get().map(|list| view! {
                    <CompleteProfile fields=list photo=photo state=saving purpose=Purpose::Profile
                        offline=offline on_save=save_profile on_later=to_tabs on_photo=send_photo />
                })}
            }.into_any(),
            Route::Tabs => view! {
                <Show when=move || pc.get() fallback=move || view! {
                    <PhoneShell who=who selected=tab bare=Signal::derive(move || tab.get() == TabId::Me)
                        inbox=0u32 offline=false on_inbox=nothing on_search=nothing>
                        <Show when=move || tab.get() == TabId::Me>{me(true)}</Show>
                    </PhoneShell>
                }>
                    <PcShell expanded=sidebar tools=Vec::new() selected=pc_section>
                        <Show when=move || pc_section.get() == "me">{me(false)}</Show>
                    </PcShell>
                </Show>
            }.into_any(),
        }}
    }
}
