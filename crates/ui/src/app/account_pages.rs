//! The reader's own account: Me, the profile, signing up and in, Settings, deleting it.

use super::github;
use super::meetings;
use super::my_badges;
use super::my_certificates;
use super::my_loans;
use super::my_pictures;
use super::push;
use super::recap;
use super::schedule;
use super::settings;
use super::tasks;
use super::workshops;
use super::{Nav, Route, Screen};
use crate::screens::club_fields::ClubFields;
use crate::screens::complete_profile::{
    self as profile, CompleteProfile, Field, Photo, Purpose, SaveState,
};
use crate::screens::create_account::{self, CreateAccount, SignupOutcome, SignupState};
use crate::screens::delete_account::{DeleteAccount, DeleteState};
use crate::screens::edit_profile::{ContactField, EditForm, EditProfile, EditState, Linked};
use crate::screens::forgot_password::{self as forgot, ForgotPassword, ResetState, ResetStep};
use crate::screens::log_in::{self, LogIn, LoginOutcome, LoginState};
use crate::screens::me::Me;
use crate::screens::shell::{PcShell, TabId, is_web};
use crate::screens::standing::Standing;
use crate::screens::ticket_files::Files;
use crate::screens::verify_email::{self, VerifyEmail, VerifyOutcome, VerifyState};
use crate::shared::task_files;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub account_screen: Callback<Route, AnyView>,
    pub me: Screen,
    pub open_edit: Callback<()>,
    pub settings_screen: Callback<(), AnyView>,
    pub standing_done: Callback<()>,
}

/// What Me's rows open.
#[derive(Clone, Copy)]
pub struct Mine {
    pub pictures: my_pictures::Section,
    pub schedule: schedule::Section,
    pub tasks: tasks::Section,
    pub loans: my_loans::Section,
    pub components: super::logistics::components::PublicList,
    pub meetings: meetings::Section,
    pub certificates: my_certificates::Section,
    pub badges: my_badges::Section,
    pub recap: recap::Section,
    pub project: Callback<()>,
}

pub fn start(
    nav: Nav,
    workshops: workshops::Section,
    settings: settings::Section,
    github: github::Section,
    mine: Mine,
    push: push::Section,
) -> Section {
    let Nav {
        account,
        manage_tools,
        offline,
        pc,
        pc_section,
        route,
        sidebar,
        tab,
        to_tabs,
        ui,
        ..
    } = nav;
    let workshops::Section {
        open_tickets,
        search_opening,
        asks_answers,
        apply_on,
        ..
    } = workshops;
    let settings::Section { open_fonts, .. } = settings;

    // Complete your profile (P0.13): the questions and answers are read when it opens;
    // if they can't be read the account is still usable, so the app opens instead.
    let fields = RwSignal::new(None::<Vec<Field>>);
    let photo = RwSignal::new(Photo::None);
    let saving = RwSignal::new(SaveState::Idle);
    // After sign-up, or because Apply needs the required ones.
    let purpose = RwSignal::new(Purpose::Profile);
    let read_profile = move || {
        fields.set(None);
        photo.set(Photo::None);
        saving.set(SaveState::Idle);
        route.set(Route::Profile);
        leptos::task::spawn_local(async move {
            let loaded = match account.server() {
                Ok((supa, s)) => profile::load(&supa, &s, photo).await,
                _ => None,
            };
            match loaded {
                Some(f) => fields.set(Some(match purpose.get_untracked() {
                    Purpose::Profile => f,
                    Purpose::Apply(_) => profile::needed(f),
                })),
                None => route.set(Route::Tabs),
            }
        });
    };
    let open_profile = move || {
        purpose.set(Purpose::Profile);
        read_profile();
    };
    Effect::new(move |_| {
        if let Some(workshop) = asks_answers.get() {
            asks_answers.set(None);
            purpose.set(Purpose::Apply(workshop));
            read_profile();
        }
    });
    let save_profile = Callback::new(move |_| {
        let Some(list) = fields.get_untracked() else {
            return;
        };
        let lang = ui.lang.get_untracked();
        let answers = profile::collect(lang, &list);
        saving.set(SaveState::Busy);
        leptos::task::spawn_local(async move {
            let result = match account.server() {
                Ok((supa, s)) => supa.save_profile(&s, &answers).await.ok(),
                _ => None,
            };
            match result {
                Some(wameedh_supa::profile::Saved::Locked) => read_profile(),
                Some(saved) => {
                    saving.set(SaveState::Idle);
                    account.load_profile();
                    let applying = matches!(purpose.get_untracked(), Purpose::Apply(_));
                    if !profile::apply_saved(lang, &list, &answers, &saved) {
                        return;
                    }
                    if applying && profile::mark_missing(lang, &list, &photo.get_untracked()) {
                        return;
                    }
                    route.set(Route::Tabs);
                    if applying {
                        apply_on.run(());
                    }
                }
                None => saving.set(SaveState::NotSaved),
            }
        });
    });

    let send_photo = Callback::new(move |file: web_sys::File| match account.server() {
        Ok((supa, s)) => profile::upload_photo(supa, s, photo, file),
        _ => photo.set(Photo::Failed(file.name(), "A-401".into())),
    });

    provide_context(profile::AnswerFiles {
        send: task_files::sender(account),
        open: Callback::new(move |(id, failed): (String, Callback<String>)| {
            task_files::open(account, id, move |code| failed.run(code));
        }),
        tidy: Callback::new(move |ids| task_files::tidy(account, ids)),
    });

    // Edit profile (P0.19). Opens once the answers and contacts are read; if they can't
    // be, Me stays.
    let edit_form = RwSignal::new(None::<EditForm>);
    let edit_state = RwSignal::new(EditState::Idle);
    let linked = RwSignal::new(Linked::None);
    // The P0.12 code screen is checking a new email from Edit profile.
    let email_change = RwSignal::new(false);
    // From the club: read beside the rest, so a slow or missing answer keeps nothing closed.
    let files = Files::new();
    task_files::sweep(account, files.loose);
    let club = ClubFields {
        list: RwSignal::new(Vec::new()),
        key: RwSignal::new(None),
        open: RwSignal::new(false),
        busy: RwSignal::new(false),
        failed: RwSignal::new(None),
        files,
        on_send: task_files::sender(account),
        on_file: Callback::new(|_| ()),
        on_save: Callback::new(|_| ()),
    };
    let read_club = async move || {
        if let Ok((supa, s)) = account.server()
            && let Some(got) = profile::kept_unless(&s, profile::CLUB_KEY, async {
                supa.my_club_fields(&s).await.ok()
            })
            .await
        {
            club.list.set(got);
        }
    };
    let club = ClubFields {
        on_file: Callback::new(move |id: String| {
            task_files::open(account, id, move |code| club.failed.set(Some(code)));
        }),
        on_save: Callback::new(move |(answer, why): (serde_json::Value, String)| {
            let Some(key) = club.key.get_untracked() else {
                return;
            };
            club.busy.set(true);
            club.failed.set(None);
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => {
                        supa.set_admin_answer(&s, &s.user.id, &key, &answer, &why)
                            .await
                    }
                    Err(code) => Err(code),
                };
                match got {
                    Ok(()) => read_club().await,
                    Err(code) => club.failed.set(Some(code.as_str().into())),
                }
                club.busy.set(false);
                club.open.set(false);
            });
        }),
        ..club
    };
    let open_edit = move || {
        edit_form.set(None);
        club.list.set(Vec::new());
        club.failed.set(None);
        leptos::task::spawn_local(async move { read_club().await });
        photo.set(Photo::None);
        edit_state.set(EditState::Idle);
        route.set(Route::EditProfile);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                route.set(Route::Tabs);
                return;
            };
            let loaded = profile::load(&supa, &s, photo).await;
            let contacts = profile::kept_unless(&s, profile::CONTACTS_KEY, async {
                supa.my_contacts(&s).await.ok()
            })
            .await;
            let name = match account.profile.get_untracked() {
                Some(p) => Some(p.full_name),
                None => supa.my_profile(&s).await.ok().map(|p| p.full_name),
            };
            match (loaded, contacts, name) {
                (Some(fields), Some(rows), Some(name)) => {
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
    // My schedule asks for the group it doesn't know.
    Effect::new(move |was: Option<u32>| {
        let n = mine.schedule.asks_group.get();
        if was.is_some_and(|w| w != n) {
            edit_from_me.run(());
        }
        n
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
            && matches!(
                route.get_untracked(),
                Route::Tickets
                    | Route::MyPictures
                    | Route::MySchedule
                    | Route::Tasks
                    | Route::TicketRules
                    | Route::Inactive
                    | Route::Badges
                    | Route::MyBadges
                    | Route::RecapAdmin
                    | Route::RecapEditor
                    | Route::Recap
                    | Route::MyLoans
                    | Route::Meetings
                    | Route::Learning
                    | Route::MyCertificates
                    | Route::Search
            )
        {
            route.set(Route::Tabs);
        }
    });

    let link_github = Callback::new(move |_: ()| {
        github.link.run((
            "edit",
            Callback::new(move |code| linked.set(Linked::Refused(code))),
        ));
    });
    // Back from GitHub.
    if let Some(said) = github.back_to_edit.get_value() {
        tab.set(TabId::Me);
        pc_section.set("me");
        match said {
            Err(code) => {
                linked.set(Linked::Refused(code));
                open_edit();
            }
            Ok(()) => leptos::task::spawn_local(async move {
                let synced = match account.server() {
                    Ok((supa, s)) => supa.sync_github(&s).await.ok().flatten(),
                    _ => None,
                };
                linked.set(match synced {
                    Some(_) => Linked::Github(None),
                    None => Linked::Refused("G-502".into()),
                });
                open_edit();
            }),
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
            let Ok((supa, s)) = account.server() else {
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
        let Ok((supa, session)) = account.server() else {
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
        let Ok((supa, session)) = account.server() else {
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
    let settings_screen = move || {
        use crate::screens::settings::Settings;
        if github.open.get() {
            return github.screen.run(!pc.get());
        }
        view! {
            <Settings switches=push.switches failed=push.failed signed_in=Signal::derive(move || account.signed_in()) offline=offline logged_out=Signal::derive(move || account.logging_out.with(Option::is_some)) on_undo=undo_log_out on_back=to_me on_terms=Callback::new(move |_| route.set(Route::Terms))
                on_github=github.open_github github=github.login on_sign_out=sign_out
                on_delete=Callback::new(move |_| route.set(Route::DeleteAccount))
                app_admin=Signal::derive(move || account.powers.with(|p| p.app_admin))
                on_fonts=open_fonts />
        }
        .into_any()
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
            <Me phone=phone inbox=nav.inbox on_inbox=nav.to_inbox on_log_in=to_log_in on_create=to_create
                on_finish=Callback::new(move |_| open_profile()) on_edit=edit_from_me on_settings=open_settings offline=offline
                on_tickets=open_tickets on_schedule=mine.schedule.open on_tasks=mine.tasks.open pictures=mine.pictures.line on_pictures=mine.pictures.open certificates=mine.certificates.line on_certificates=mine.certificates.open badges=mine.badges.line on_badges=mine.badges.open recap=mine.recap.line on_recap=mine.recap.open loans=mine.loans.line on_loans=mine.loans.open on_project=mine.project components=mine.components.seen on_components=mine.components.from_me meetings=mine.meetings.any on_meetings=mine.meetings.open on_card=Callback::new(move |_| route.set(Route::MemberCard))>
                {card.then(|| view! { <crate::screens::shell::HomeScreenCard /> })}
            </Me>
        }
    };

    // P0.22 over everything: Understood marks the suspension read (R12); Log in and
    // Sign in with another account open Log in.
    let standing_done = Callback::new(move |_| {
        let Some(st) = account.standing.get_untracked() else {
            return;
        };
        account.standing.set(None);
        match st {
            Standing::Suspended(x) => {
                if let Ok((supa, s)) = account.server() {
                    leptos::task::spawn_local(async move {
                        let _ = supa.suspension_seen(&s, &x.id).await;
                    });
                }
            }
            _ => route.set(Route::LogIn),
        }
    });

    // The full-screen steps of an account: logging in, signing up, the profile, the card.
    let account_screen = move |step: Route| {
        match step {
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
                        <CompleteProfile fields=list photo=photo state=saving purpose=purpose.get_untracked()
                            offline=offline on_save=save_profile on_later=to_tabs on_photo=send_photo />
                    })}
                }.into_any(),
                Route::EditProfile => {
                    let screen = move || edit_form.get().map(|form| view! {
                        <EditProfile form=form photo=photo state=edit_state linked=linked offline=offline
                            on_save=save_edit on_back=to_me on_link_github=link_github on_photo=send_photo club=club />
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
                Route::DeleteAccount => view! {
                    <Show when=move || pc.get() fallback=move || view! { <div class="delete-phone">{delete_screen()}</div> }>
                        <PcShell expanded=sidebar tools=manage_tools selected=pc_section>{delete_screen()}</PcShell>
                    </Show>
                }.into_any(),
                _ => ().into_any(),
    }
    };
    Section {
        account_screen: Callback::new(move |step| account_screen(step).into_any()),
        me: Callback::new(move |phone| me(phone).into_any()),
        open_edit: Callback::new(move |()| open_edit()),
        settings_screen: Callback::new(move |()| settings_screen.into_any()),
        standing_done,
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
