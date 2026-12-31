//! Debug pages for an account: signing up and in, the profile, Me, Settings.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::{AppShell, Ui};
use crate::screens::delete_account::{DeleteAccount, DeleteState};
use crate::screens::shell::{PcShell, use_pc, use_sidebar};
use crate::screens::standing::{Standing, StandingScreen};
use crate::session::Account;

/// `#signup-`
pub fn sign_up(ui: Ui, state: String) -> AnyView {
    use crate::screens::create_account::{CreateAccount, SignupOutcome, SignupState, attempt};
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
    view! {
        <main id="app"><CreateAccount name=name email=email password=password state=signup offline=offline
            on_submit=submit on_back=nothing on_log_in=nothing /></main>
    }
    .into_any()
}

/// The two kinds a question can have beyond Figma's nine: several choices and a file.
fn several_and_file(state: &str) -> Vec<crate::screens::complete_profile::Field> {
    use crate::screens::complete_profile::Field;
    let questions: Vec<wameedh_supa::profile::Question> =
        serde_json::from_value(serde_json::json!([
            { "id": "m1", "key": "likes", "kind": "multi_choice", "required": false, "locks": true,
              "label": { "en": "What do you want to learn?", "fr": "Que veux-tu apprendre ?", "ar": "ماذا تريد أن تتعلم؟" },
              "hint": { "en": "Tick all that apply", "fr": "Coche tout ce qui te va", "ar": "اختر كل ما يناسبك" },
              "options": [
                { "value": "pcb", "en": "PCB design", "fr": "Conception de PCB", "ar": "تصميم الدارات المطبوعة" },
                { "value": "code", "en": "Programming", "fr": "Programmation", "ar": "البرمجة" },
                { "value": "print", "en": "3D printing", "fr": "Impression 3D", "ar": "الطباعة ثلاثية الأبعاد" }] },
            { "id": "m2", "key": "cv", "kind": "file", "required": true, "locks": true,
              "label": { "en": "Your CV", "fr": "Ton CV", "ar": "سيرتك الذاتية" } }
        ]))
        .expect("sample questions parse");
    let locked = state == "morelocked";
    let list: Vec<Field> = questions
        .into_iter()
        .map(|q| {
            let value = if q.key == "cv" {
                r#"{"id":"f1","name":"amina-cv.pdf","mime":"application/pdf","size":180000}"#
            } else {
                r#"["pcb","print"]"#
            };
            Field::new(q, value, locked)
        })
        .collect();
    if let Some(one) = list[1]
        .files
        .and_then(|f| f.list.get_untracked().first().copied())
    {
        one.sent.update(|s| match state {
            "moresending" => {
                s.id = None;
                s.going = Some(40);
            }
            "morefailed" => {
                s.id = None;
                s.failed = Some("F-502".into());
            }
            _ => {}
        });
    }
    list
}

/// `#profile-`
pub fn complete_profile(ui: Ui, account: Account, state: String) -> AnyView {
    use crate::screens::complete_profile::{
        self as profile, CompleteProfile, Field, Photo, Purpose, SaveState,
    };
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
        let mut list: Vec<Field> = profile::sample_questions()
            .into_iter()
            .map(|q| {
                let v = sample(&q.key);
                Field::new(q, v, false)
            })
            .collect();
        if state.starts_with("more") {
            list.truncate(4);
            list.extend(several_and_file(&state));
        }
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
    view! {
        <main id="app">{move || fields.get().map(|list| view! {
            <CompleteProfile fields=list photo=photo state=saving purpose=purpose.clone()
                offline=offline on_save=save on_later=nothing />
        })}</main>
    }
    .into_any()
}

/// `#edit-`
pub fn edit_profile(ui: Ui, state: String) -> AnyView {
    use crate::screens::complete_profile::{self as profile, Field, Photo};
    use crate::screens::edit_profile::{ContactField, EditForm, EditProfile, EditState, Linked};
    use crate::screens::shell::{PcShell, use_pc, use_sidebar};
    use wameedh_supa::profile::Contact;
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
    let of_club = state.starts_with("club");
    let club = crate::screens::club_fields::sample(of_club, &state);
    if of_club {
        set_timeout(
            || {
                if let Ok(Some(el)) = document().query_selector(".contact-note") {
                    el.scroll_into_view_with_bool(false);
                }
            },
            std::time::Duration::from_millis(100),
        );
    }
    let screen = move || {
        let form = form.get_value();
        view! {
            <EditProfile form=form photo=photo state=edit_state linked=linked offline=offline
                on_save=Callback::new(move |_| edit_state.set(EditState::Saved)) on_back=nothing
                on_link_github=nothing club=club sample_sheet=sheet.unwrap_or(("", "")) />
        }
    };
    view! {
        <main id="app">
            <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen}</div> }>
                <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
            </Show>
        </main>
    }
    .into_any()
}

/// `#standing-`
pub fn standing(ui: Ui, state: String) -> AnyView {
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
    view! {
        <main id="app"><StandingScreen standing=standing pc=pc on_done=Callback::new(|_| ()) /></main>
    }
    .into_any()
}

/// `#delete-`
pub fn delete_account(state: String) -> AnyView {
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
    view! {
        <main id="app">
            <Show when=move || pc.get() fallback=move || view! { <div class="delete-phone">{screen}</div> }>
                <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
            </Show>
        </main>
    }
    .into_any()
}

/// `#lg-`
pub fn link_github(state: String) -> AnyView {
    use crate::screens::link_github::LinkGithubPreview;
    let pc = use_pc();
    let sidebar = use_sidebar();
    let section = RwSignal::new("settings");
    let state = StoredValue::new(state);
    view! {
        <main id="app">
            <Show when=move || pc.get() fallback=move || view! {
                <div class="settings-phone"><LinkGithubPreview state=state.get_value() phone=true /></div>
            }>
                <PcShell expanded=sidebar tools=Vec::new() selected=section>
                    <LinkGithubPreview state=state.get_value() phone=false />
                </PcShell>
            </Show>
        </main>
    }
    .into_any()
}

/// `#settings-`
pub fn settings(state: String) -> AnyView {
    use crate::screens::settings::Settings;
    let pc = use_pc();
    let sidebar = use_sidebar();
    let section = RwSignal::new("settings");
    let nothing = Callback::new(|_| ());
    let logged_out = Signal::stored(state == "signing" || state == "undo");
    let signed_in = Signal::stored(!matches!(state.as_str(), "visitor" | "signing" | "undo"));
    let offline = Signal::stored(state == "offline");
    let admin = Signal::stored(state == "admin");
    let switches = [true, state != "notsaved", true].map(RwSignal::new);
    let failed = Signal::stored((state == "notsaved").then(|| "D-503".to_string()));
    let screen = move || {
        view! {
            <Settings switches=switches failed=failed signed_in=signed_in offline=offline logged_out=logged_out on_undo=nothing
                on_back=nothing on_terms=nothing on_github=nothing
                on_sign_out=nothing on_delete=nothing
                app_admin=admin
                on_fonts=nothing />
        }
    };
    view! {
        <main id="app">
            <Show when=move || pc.get() fallback=move || view! { <div class="settings-phone">{screen}</div> }>
                <PcShell expanded=sidebar tools=Vec::new() selected=section>{screen}</PcShell>
            </Show>
        </main>
    }
    .into_any()
}

/// `#me-`
pub fn me(ui: Ui, account: Account, state: String, is_card: bool) -> AnyView {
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
        if is_card || matches!(state.as_str(), "full" | "offline" | "error") {
            account
                .card
                .set((state != "loading").then(|| wameedh_supa::card::MyCard {
                    member: true,
                    card: Some("W-0142".into()),
                    code: None,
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
    if state == "full" {
        provide_context(crate::app::SeesComponents);
    }
    let offline_sample = state == "offline";
    if is_card {
        return view! {
            <main id="app"><crate::screens::member_card::MemberCardScreen
                offline=Signal::stored(offline_sample) on_back=Callback::new(|_| ()) /></main>
        }
        .into_any();
    }
    view! { <main id="app"><AppShell account=account start_on_me=true offline_sample=offline_sample /></main> }
        .into_any()
}

/// `#verify-`
pub fn verify_email(state: String) -> AnyView {
    use crate::screens::verify_email::{VerifyEmail, VerifyState};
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
    view! {
        <main id="app"><VerifyEmail email="example@gmail.com".to_string() code=code state=verify resent=resent
            resend_at=resend_at offline=offline on_verify=Callback::new(|_| ()) on_resend=nothing
            on_change_email=nothing on_back=nothing /></main>
    }
    .into_any()
}

/// `#forgot-`
pub fn forgot_password(state: String) -> AnyView {
    use crate::screens::forgot_password::{ForgotPassword, ResetState, ResetStep};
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
    view! {
        <main id="app"><ForgotPassword step=step state=reset ident=ident code=code password=password
            resend_at=resend_at offline=offline on_send=nothing on_check=Callback::new(|_| ())
            on_save=nothing on_back=nothing /></main>
    }
    .into_any()
}

/// `#signin`
pub fn sign_in_sheet() -> AnyView {
    use crate::screens::sign_in_sheet::{NeedsAccount, SignInSheet};
    let open = RwSignal::new(false);
    request_animation_frame(move || open.set(true));
    let nothing = Callback::new(|_| ());
    view! {
        <main id="app"><SignInSheet open=open action=NeedsAccount::Apply on_log_in=nothing on_create=nothing /></main>
    }
    .into_any()
}

/// `#login-live`
pub fn log_in_live() -> AnyView {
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
    view! {
        <main id="app"><LogIn ident=ident password=password state=login offline=offline_signal()
            on_submit=submit on_back=nothing on_forgot=nothing on_create=nothing /></main>
    }
    .into_any()
}

/// `#login-`
pub fn log_in(state: String) -> AnyView {
    use crate::screens::log_in::{LogIn, LoginState};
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
    view! {
        <main id="app"><LogIn ident=ident password=password state=login offline=offline
            on_submit=Callback::new(move |_| login.set(LoginState::Busy))
            on_back=nothing on_forgot=nothing on_create=nothing /></main>
    }
    .into_any()
}
