//! P4.07 The check page (section 104:4622): what a certificate's QR opens, for anyone, without
//! an account. app.wameedh.tech/verify/<code>, and /verify to type a code.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::given::{Checked, Shown};

use super::certificate_design::said;
use super::certificate_paper::CertificatePaper;
use super::certificate_person::{facts, member_rows};
use super::check_parts::{CheckPartsView, called};
use super::my_certificates::month;
use crate::app::Ui;
use crate::controls::{Button, Lockup, SkeletonRow, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::shared::load::load_error;

const EMAIL: &str = "wameedh.sc@gmail.com";

#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// Nothing asked yet.
    Ask,
    Loading,
    Found(Box<Checked>),
    /// No certificate has it.
    Unknown(String),
    Error(String),
}

/// `/verify/W-2026-0142`: what was asked; empty for `/verify`. None anywhere else.
pub fn asked(path: &str) -> Option<String> {
    let rest = path.strip_prefix("/verify")?;
    match rest.strip_prefix('/') {
        Some(code) => Some(code.trim_end_matches('/').to_string()),
        None => rest.is_empty().then(String::new),
    }
}

/// As it is printed: capitals, no spaces.
fn neat(code: &str) -> String {
    code.chars()
        .filter(|c| !c.is_whitespace())
        .take(40)
        .collect::<String>()
        .to_uppercase()
}

/// The page itself, reading its code from the address.
#[component]
pub fn CheckAt(code: String) -> impl IntoView {
    let state = RwSignal::new(Check::Ask);
    let read = move |code: String| {
        state.set(Check::Loading);
        leptos::task::spawn_local(async move {
            let got = match crate::session::supa() {
                Some(supa) => supa.check_certificate(&code).await,
                None => Err(ErrorCode::N500),
            };
            state.set(match got {
                Ok(Some(c)) => Check::Found(Box::new(c)),
                Ok(None) => Check::Unknown(code),
                Err(e) => Check::Error(e.as_str().into()),
            });
        });
    };
    let now = StoredValue::new(neat(&code));
    if !now.with_value(String::is_empty) {
        read(now.get_value());
    }
    let on_check = Callback::new(move |code: String| {
        let code = neat(&code);
        if code.is_empty() {
            return;
        }
        now.set_value(code.clone());
        // The address holds it, so it can be passed on.
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(
                &wasm_bindgen::JsValue::NULL,
                "",
                Some(&format!("/verify/{}", js_sys::encode_uri_component(&code))),
            );
        }
        read(code);
    });
    let on_retry = Callback::new(move |()| read(now.get_value()));
    view! { <CheckPage state=state.into() on_check=on_check on_retry=on_retry /> }
}

#[component]
pub fn CheckPage(
    state: Signal<Check>,
    on_check: Callback<String>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let code = RwSignal::new(String::new());
    let with_code = move |key: &str, code: &str| {
        let mut a = FluentArgs::new();
        // The code stays on one line: a word joiner on each side of its hyphens.
        a.set("code", code.replace('-', "\u{2060}-\u{2060}"));
        t(ui.lang.get(), key, Some(&a))
    };
    // "..., or email wameedh.sc@gmail.com. Error C-404", the address a link.
    let with_email = move |key: &str| {
        let mut a = FluentArgs::new();
        a.set("email", EMAIL);
        let said = t(ui.lang.get(), key, Some(&a));
        let (before, after) = said.split_once(EMAIL).unwrap_or((said.as_str(), ""));
        view! {
            <p class="chk-line t-body">
                {before.to_string()}<a href=format!("mailto:{EMAIL}") dir="ltr">{EMAIL}</a>{after.to_string()}
            </p>
        }
    };
    let ask = move || {
        view! {
            <form class="chk-ask" on:submit=move |ev| { ev.prevent_default(); on_check.run(code.get_untracked()); }>
                <h1 class="t-large-title">{tr("chk-title")}</h1>
                <TextField label=tr("chk-code") value=code autocomplete="off" />
                <Button label=tr("chk-check") submit=true />
            </form>
        }
    };
    let found = move |c: Checked| {
        let lang = ui.lang.get();
        let team = !c.members.is_empty();
        let of_event = c.role != "special" && !c.about.is_empty();
        let name = if of_event
            && c.page
                .project
                .as_ref()
                .is_some_and(|_| matches!(c.role.as_str(), "attendee" | "team"))
        {
            said(
                lang,
                "ckp-their-project",
                &[("name", called(&c.name, team))],
            )
        } else {
            c.about.clone()
        };
        let wide = !c.page.is_empty();
        let alone = wide && !of_event;
        // A team's, or one for no event: one column on a PC (467:386, 467:474).
        let column = alone || team;
        // What a team did is said over its members already.
        let name = if team && !of_event {
            String::new()
        } else {
            name
        };
        let more = wide.then(|| view! {
            <div class="chk-more"><CheckPartsView parts=c.page.clone() project=name code=Some(c.code.clone()) alone=alone /></div>
        });
        let rows = [
            ("cc-student-id", c.student_id.clone().unwrap_or_default()),
            // One for no event is called by what it is for, over its parts.
            (
                "chk-workshop",
                if of_event || !wide {
                    c.about.clone()
                } else {
                    String::new()
                },
            ),
            ("chk-issued", month(lang, &c.month)),
        ];
        let rows = rows
            .into_iter()
            .filter(|(_, v)| !v.is_empty())
            .map(|(k, v)| (t(lang, k, None), v))
            .collect();
        // Drawn on a wide screen, when it is on the club's own page; on a phone the paper
        // is what they hold.
        let paper = (c.plain && !column).then(|| {
            let now = Shown {
                name: c.name.clone(),
                line: c.line.clone(),
                about: c.about.clone(),
                month: c.month.clone(),
                role: c.role.clone(),
                president: c.president.clone(),
                ..Shown::default()
            };
            view! {
                <div class="chk-paper">
                    <CertificatePaper id=String::new() code=c.code.clone() now=now
                        pictures=RwSignal::new(Default::default()) on_picture=Callback::new(|_| ()) />
                </div>
            }
        });
        view! {
            <div class="chk-found" class:chk-wide=wide && !column class:chk-alone=column>
                <div class="chk-first">
                <p class="chk-from t-label"><IconView icon=Icon::Check size=20 /><span>{with_code("chk-from", &c.code)}</span></p>
                <h1 class="chk-name t-large-title" dir="auto">{c.name.clone()}</h1>
                    // A team's says what it did, as on the paper, then who is in it (119:22091).
                    {match c.line.clone().filter(|_| team) {
                        Some(l) => view! { <p class="chk-line t-body" dir="auto">{capital(&l)}</p> }.into_any(),
                        None => facts(rows).into_any(),
                    }}
                    {team.then(|| view! {
                        <section class="chk-part">
                            <h2 class="t-headline">{t(lang, "ca-members", None)}</h2>
                            {facts(member_rows(&c.members))}
                        </section>
                    })}
                    {paper}
                </div>
                {more}
            </div>
        }
    };
    view! {
        <div class="chk">
            <a class="chk-logo" href="https://wameedh.tech"><Lockup /></a>
            <div class="chk-main" aria-live="polite">
                {move || match state.get() {
                    Check::Ask => ask().into_any(),
                    Check::Loading => view! {
                        <div class="chk-said" aria-busy="true"><SkeletonRow /><SkeletonRow /><SkeletonRow /></div>
                    }.into_any(),
                    Check::Found(c) if c.withdrawn => view! {
                        <div class="chk-said">
                            <h1 class="t-title">{with_code("chk-withdrawn", &c.code)}</h1>
                            {with_email("chk-withdrawn-body")}
                        </div>
                    }.into_any(),
                    Check::Found(c) => found(*c).into_any(),
                    Check::Unknown(c) => view! {
                        <div class="chk-said">
                            <h1 class="t-title">{with_code("chk-unknown", &c)}</h1>
                            {with_email("chk-unknown-body")}
                        </div>
                    }.into_any(),
                    Check::Error(code) => view! {
                        <div class="chk-said">{load_error(ui.lang.get(), "chk-error", code, on_retry)}</div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

/// "Won first place", for a line that starts a page.
fn capital(line: &str) -> String {
    let mut c = line.chars();
    c.next()
        .map(|a| a.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

#[cfg(debug_assertions)]
fn sample_page(state: &str) -> wameedh_supa::check_pages::CheckParts {
    use wameedh_supa::check_pages::{CheckParts, Project, ShownFile};
    use wameedh_supa::session_content::Attached;
    let file = |name: &str, size: u64, theirs: bool| ShownFile {
        of: Attached {
            file: Some("f".into()),
            name: Some(name.into()),
            size: Some(size),
            ..Attached::default()
        },
        theirs,
    };
    match state {
        "project" => CheckParts {
            covered: vec![
                "Blink: GPIO and clocks".into(),
                "I2C and a temperature sensor".into(),
                "A small project".into(),
            ],
            repo: Some("https://github.com/wameedh/embedded-systems".into()),
            project: Some(Project {
                text: Some("The alert system: the buzzer sounds past 30 °C and each alert is logged over UART.".into()),
                repo: Some("https://github.com/amina-bk/alert-system".into()),
                files: vec![file("main.c", 4_000, true), file("alert-demo.jpg", 900_000, true)],
            }),
            tasks: Vec::new(),
        },
        "team" => CheckParts {
            project: Some(Project {
                repo: Some("https://github.com/wameedh-ohm/line-follower".into()),
                files: vec![file("README.pdf", 200_000, false)],
                ..Project::default()
            }),
            ..CheckParts::default()
        },
        "onitsown" => CheckParts {
            project: Some(Project {
                text: Some("Built a line-following robot with two classmates. Second of 34 teams".into()),
                repo: Some("https://github.com/yanis-am/line-follower".into()),
                files: vec![file("results-oran-2027.pdf", 300_000, false), file("podium.jpg", 2_000_000, false)],
            }),
            ..CheckParts::default()
        },
        _ => CheckParts::default(),
    }
}

/// `#check-*`: P4.07 with Figma's certificate (104:4623, 113:17699).
#[cfg(debug_assertions)]
#[component]
pub fn CheckPreview(state: String) -> impl IntoView {
    let one = Checked {
        code: "W-2026-0142".into(),
        name: "Amina Belkacem".into(),
        student_id: Some("202431211504".into()),
        about: "Embedded Systems".into(),
        month: "2026-12".into(),
        role: "attendee".into(),
        president: Some("Yacine Ouali".into()),
        plain: state != "owndesign",
        withdrawn: state == "withdrawn",
        page: sample_page(&state),
        ..Checked::default()
    };
    let one = if state == "onitsown" {
        Checked {
            code: "W-2027-0044".into(),
            name: "Yanis Amrani".into(),
            student_id: Some("202331204410".into()),
            about: "Placed second at the National Arduino Challenge, Oran".into(),
            month: "2027-02".into(),
            role: "special".into(),
            ..one
        }
    } else if state == "team" {
        let member = |name: &str, n: &str| wameedh_supa::given::Member {
            name: name.into(),
            student_id: Some(n.into()),
        };
        Checked {
            code: "W-2027-0031".into(),
            name: "Team Ohm".into(),
            student_id: None,
            about: "Robotics contest".into(),
            line: Some("won first place in the Robotics contest, March 2027".into()),
            month: "2027-03".into(),
            role: "team".into(),
            members: vec![
                member("Yanis Amrani", "202331204410"),
                member("Lydia Ferhat", "202431208872"),
                member("Sofiane Kaci", "202331201935"),
            ],
            ..one
        }
    } else {
        one
    };
    let now = Signal::stored(match state.as_str() {
        "ask" => Check::Ask,
        "loading" => Check::Loading,
        "unknown" => Check::Unknown("W-2026-9999".into()),
        "error" => Check::Error("D-503".into()),
        _ => Check::Found(Box::new(one)),
    });
    view! {
        <main id="app"><CheckPage state=now on_check=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) /></main>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_address_says_which_certificate() {
        assert_eq!(asked("/verify/W-2026-0142").as_deref(), Some("W-2026-0142"));
        assert_eq!(asked("/verify").as_deref(), Some(""));
        assert_eq!(asked("/verify/").as_deref(), Some(""));
        assert_eq!(asked("/verifying"), None);
        assert_eq!(asked("/w/verify"), None);
        assert_eq!(neat(" w-2026-0142 "), "W-2026-0142");
    }
}
