//! P0.45 Public profile (R70, R74): what everyone signed in sees of someone. PC
//! (243:113852): two 420 columns 48 apart, 40/48 in; the left holds the photo (88), the
//! name, the titles and "L3, member since October 2025", then Contact; the right holds
//! the stars, the projects and the achievements. Phone (243:113232): back, Admin view
//! (the people power) and Share in the bar, then the same blocks in one column: stars,
//! contact, projects, achievements. A block with nothing in it doesn't show (243:113380).
//! About: the answers everyone sees (P0.41 "Who sees the answer"), under Contact and drawn as
//! its rows; a file opens.
//! Stars (P0.49): "3 stars", then each star's day, newest first; what a star was for
//! stays on the admin side (R151). Projects and achievements (phase 6) join when they exist.
//! States: loading (243:113492), not found W-404 (243:113592), error (243:113682).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{PersonResult, PublicContact, PublicProfile};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow,
    StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::my_badges::{BadgeGrid, BadgeSheet};
use crate::screens::people::title_name;
use crate::screens::person::{answer_file, answer_said};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileState {
    Loading,
    NotFound,
    Error(String),
    Ready(Box<PublicProfile>),
}

/// "0661 08 52 17": an Algerian number (stored "+213661085217") in its usual groups;
/// anything else as stored.
pub fn spaced_phone(n: &str) -> String {
    let d: String = n.chars().filter(|c| !c.is_whitespace()).collect();
    let d = match d.strip_prefix("+213") {
        Some(rest) => format!("0{rest}"),
        None => d,
    };
    if d.len() == 10 && d.chars().all(|c| c.is_ascii_digit()) {
        format!("{} {} {} {}", &d[..4], &d[4..6], &d[6..8], &d[8..])
    } else {
        n.to_string()
    }
}

/// What a contact row says under its name, and where it leads.
pub fn contact_shown(c: &PublicContact) -> (String, String) {
    let v = c.value.trim();
    match c.kind.as_str() {
        "email" => (v.to_string(), format!("mailto:{v}")),
        "phone" => (spaced_phone(v), format!("tel:{}", v.replace(' ', ""))),
        "linkedin" => (v.to_string(), format!("https://{v}")),
        "instagram" => (format!("@{v}"), format!("https://instagram.com/{v}")),
        "telegram" => (format!("@{v}"), format!("https://t.me/{v}")),
        "github" => (format!("github.com/{v}"), format!("https://github.com/{v}")),
        _ => (v.to_string(), String::new()),
    }
}

/// "Media team, Vice-president".
pub fn titles_line(lang: Lang, p: &PublicProfile) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    p.titles
        .iter()
        .map(|tn| title_name(lang, tn.builtin.as_deref(), &tn.name))
        .collect::<Vec<_>>()
        .join(sep)
}

/// "L3, member since October 2025".
pub fn since_line(lang: Lang, p: &PublicProfile) -> String {
    let mut a = FluentArgs::new();
    a.set(
        "since",
        Day::parse(&p.since)
            .map(|d| d.month_year(lang))
            .unwrap_or_default(),
    );
    match p.level.as_deref().filter(|l| !l.is_empty()) {
        Some(level) => {
            a.set("level", level.to_string());
            t(lang, "pp-line", Some(&a))
        }
        None => t(lang, "pp-line-no-level", Some(&a)),
    }
}

/// A picture held in memory as an object URL (the photo read through the server).
pub fn bytes_url(bytes: &[u8]) -> Option<String> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let blob = web_sys::Blob::new_with_u8_array_sequence(&parts).ok()?;
    web_sys::Url::create_object_url_with_blob(&blob).ok()
}

/// The profile's link, app.wameedh.tech/u/<id>: the phone's share sheet where there is
/// one, else copied.
pub fn share(id: &str) {
    share_path(&format!("/u/{id}"));
}

/// The same for any page of the app. Whether it was copied.
pub fn share_path(path: &str) -> bool {
    let url = format!("{}{path}", crate::addresses::origin());
    let nav = window().navigator();
    let data = web_sys::ShareData::new();
    data.set_url(&url);
    if js_sys::Reflect::has(&nav, &"share".into()).unwrap_or(false) {
        let _ = nav.share_with_data(&data);
        false
    } else {
        let _ = nav.clipboard().write_text(&url);
        true
    }
}

#[component]
pub fn PublicProfileScreen(
    #[prop(into)] state: Signal<ProfileState>,
    /// The photo, ready to show (an object URL), when there is one.
    #[prop(into)]
    photo: Signal<Option<String>>,
    phone: bool,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// The people power: Admin view opens the Person page (P0.31) for this id.
    #[prop(optional)]
    on_admin_view: Option<Callback<String>>,
    /// Shares the profile's link (the phone's share sheet).
    #[prop(optional)]
    on_share: Option<Callback<()>>,
    /// Opens the file somebody answered with, by its id.
    #[prop(optional)]
    on_file: Option<Callback<String>>,
    /// The code when it didn't open.
    #[prop(optional, into)]
    file_failed: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));

    let top = move |p: &PublicProfile, lang: Lang| {
        let titles = titles_line(lang, p);
        let line = since_line(lang, p);
        view! {
            <div class="pp-top">
                <div class="pp-photo">
                    {move || match photo.get() {
                        Some(src) => view! { <img src=src alt="" /> }.into_any(),
                        None => view! { <IconView icon=Icon::Me size=32 /> }.into_any(),
                    }}
                </div>
                <div class="pp-who">
                    <h1 class="t-large-title pp-name">{p.full_name.clone()}</h1>
                    {(!titles.is_empty()).then(|| view! { <p class="t-body pp-titles">{titles}</p> })}
                    <p class="t-caption pp-since">{line}</p>
                </div>
            </div>
        }
    };
    let contact = move |p: &PublicProfile| {
        (!p.contacts.is_empty()).then(|| {
            let rows = p
                .contacts
                .iter()
                .map(|c| {
                    let (shown, href) = contact_shown(c);
                    let open = Callback::new(move |_| {
                        if !href.is_empty() {
                            let _ = window().open_with_url_and_target(&href, "_blank");
                        }
                    });
                    view! {
                        <ListRow title=tr(contact_key(&c.kind)) caption=Signal::stored(shown)
                            end=RowEnd::Chevron on_click=open />
                    }
                })
                .collect_view();
            view! {
                <section class="pp-block">
                    <SectionHeader title=tr("pp-contact") />
                    <ListCard>{rows}</ListCard>
                </section>
            }
        })
    };

    let about = move |p: &PublicProfile, lang: Lang| {
        let rows = p
            .answers
            .iter()
            .filter_map(|a| {
                let said = answer_said(lang, a);
                if said.is_empty() {
                    return None;
                }
                let title = a.label.get(lang.tag()).to_string();
                let open = answer_file(a).zip(on_file).map(|(f, cb)| {
                    Callback::new(move |_| cb.run(f.id.clone()))
                });
                Some(match open {
                    Some(open) => view! {
                        <ListRow title=title caption=Signal::stored(said) end=RowEnd::Chevron on_click=open />
                    }
                    .into_any(),
                    None => view! {
                        <ListRow title=title caption=Signal::stored(said) end=RowEnd::Nothing />
                    }
                    .into_any(),
                })
            })
            .collect::<Vec<_>>();
        (!rows.is_empty()).then(|| {
            view! {
                <section class="pp-block">
                    <SectionHeader title=tr("pp-about") />
                    <ListCard>{rows}</ListCard>
                    {move || file_failed.get().map(|code| {
                        let mut a = FluentArgs::new();
                        a.set("code", code);
                        view! {
                            <p class="form-message form-message-error t-label-regular" role="alert">
                                <IconView icon=Icon::Alert size=18 />
                                <span>{t(ui.lang.get(), "ct-file-not-opened", Some(&a))}</span>
                            </p>
                        }
                    })}
                </section>
            }
        })
    };

    let stars = move |p: &PublicProfile, lang: Lang| {
        p.stars.clone().filter(|d| !d.is_empty()).map(|days| {
            let mut a = FluentArgs::new();
            a.set("n", days.len());
            let title = t(lang, "pp-stars", Some(&a));
            let rows = days
                .into_iter()
                .map(|d| {
                    let day = Day::parse(&d).map(|x| x.format_with_weekday(lang)).unwrap_or(d);
                    view! {
                        <li class="pp-star t-body"><IconView icon=Icon::Star size=20 /><span>{day}</span></li>
                    }
                })
                .collect_view();
            view! {
                <section class="pp-block">
                    <SectionHeader title=Signal::stored(title) />
                    <ul class="pp-stars">{rows}</ul>
                </section>
            }
        })
    };

    // P8.01: every badge, with its words when pointed at or opened.
    let badge = RwSignal::new(None);
    let badge_open = RwSignal::new(false);
    let this_year = js_sys::Date::new_0().get_full_year() as i32;
    let badges = move |p: &PublicProfile| {
        (!p.badges.is_empty()).then(|| {
            let open = Callback::new(move |x| {
                badge.set(Some(x));
                badge_open.set(true);
            });
            view! {
                <section class="pp-block">
                    <SectionHeader title=tr("bdg-tab-badges") />
                    <BadgeGrid badges=p.badges.clone() this_year=this_year phone=phone on_open=open />
                </section>
            }
        })
    };

    // P6.04: the results they were part of; a press opens one in Club.
    let opens = use_context::<crate::screens::achievement::OpensResult>();
    let results = move |p: &PublicProfile, lang: Lang| {
        let part = |title: &'static str, all: Vec<&PersonResult>| {
            if all.is_empty() {
                return None;
            }
            let rows = all
                .into_iter()
                .map(|r| {
                    let id = r.id.clone();
                    let go = Callback::new(move |()| {
                        if let Some(o) = opens {
                            o.0.run(id.clone());
                        }
                    });
                    let title =
                        crate::screens::achievement::said(lang, &r.event, r.result.as_deref());
                    // A project of theirs has its kind and its year.
                    let under = match &r.work {
                        Some(w) => Some(crate::screens::member_works::kind_line(
                            lang,
                            Some(w),
                            r.day.as_deref(),
                        ))
                        .filter(|l| !l.is_empty()),
                        None => r.part.clone(),
                    };
                    match under {
                        Some(part) => view! { <ListRow title=title caption=part end=RowEnd::Chevron on_click=go /> }.into_any(),
                        None => view! { <ListRow title=title end=RowEnd::Chevron on_click=go /> }.into_any(),
                    }
                })
                .collect_view();
            Some(view! {
                <section class="pp-block">
                    <SectionHeader title=tr(title) />
                    <ListCard>{rows}</ListCard>
                </section>
            })
        };
        let (works, won): (Vec<_>, Vec<_>) = p.results.iter().partition(|r| r.work.is_some());
        let (works, won) = (part("mwk-profile", works), part("ach-title", won));
        view! { {works} {won} }
    };

    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            ProfileState::Loading => view! {
                <div class="pp-skeleton" aria-busy="true">
                    <div class="pp-skeleton-card"><span></span><span></span><span></span></div>
                    {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            ProfileState::NotFound => view! {
                <StateBlock icon=Icon::Alert title=t(lang, "pp-not-found", None)
                    body=t(lang, "pp-not-found-body", None) />
            }
            .into_any(),
            ProfileState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "pp-error", None)
                        body=t(lang, "pp-error-body", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            ProfileState::Ready(p) => {
                if phone {
                    view! {
                        <div class="pp-column">
                            {top(&p, lang)}
                            {stars(&p, lang)}
                            {badges(&p)}
                            {results(&p, lang)}
                            {contact(&p)}
                            {about(&p, lang)}
                        </div>
                    }
                    .into_any()
                } else {
                    view! {
                        <div class="pp-two">
                            <div class="pp-column">
                                {top(&p, lang)}
                                {contact(&p)}
                                {about(&p, lang)}
                            </div>
                            <div class="pp-column">{stars(&p, lang)}{badges(&p)}{results(&p, lang)}</div>
                        </div>
                    }
                    .into_any()
                }
            }
        }
    };

    let admin = move || match (on_admin_view, state.get()) {
        (Some(cb), ProfileState::Ready(p)) if p.admin_view => {
            let id = p.id.clone();
            Some(view! {
                <Button label=tr("pp-admin-view") kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| cb.run(id.clone())) />
            })
        }
        _ => None,
    };
    view! {
        <div class="pp" class:pp-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav pp-nav">
                    {on_back.map(|cb| view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=cb /> })}
                    <span class="pp-nav-end">
                        {admin}
                        {on_share.map(|cb| view! { <IconButton icon=Icon::Share label=tr("pp-share") on_click=cb /> })}
                    </span>
                </nav>
            })}
            {(!phone).then(|| on_back.map(|cb| view! {
                <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=cb /></nav>
            }))}
            {body}
        </div>
        <BadgeSheet open=badge_open shown=badge this_year=this_year />
    }
}

pub fn contact_key(kind: &str) -> &'static str {
    match kind {
        "phone" => "contact-phone",
        "email" => "contact-email",
        "linkedin" => "contact-linkedin",
        "instagram" => "contact-instagram",
        "telegram" => "contact-telegram",
        _ => "contact-github",
    }
}

/// Debug page `#pp-{full,board,little,about,admin,loading,notfound,error,long}`, as Figma.
#[cfg(debug_assertions)]
#[component]
pub fn PublicProfilePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let ar = ui.lang.get_untracked() == Lang::Ar;
    let (name, titles, contacts) = match state.as_str() {
        "board" => (
            if ar {
                "عبد الله عطية"
            } else {
                "Abdallah Attia"
            },
            vec![("President", "president"), ("App admin", "app_admin")],
            serde_json::json!([
                { "kind": "email", "value": "abdallah.attia@wameedh.tech" },
                { "kind": "phone", "value": "+213661085217" },
                { "kind": "linkedin", "value": "linkedin.com/in/abdallah-attia" },
                { "kind": "telegram", "value": "abdallah_attia" }
            ]),
        ),
        "little" => (
            if ar {
                "سفيان عمراني"
            } else {
                "Sofiane Amrani"
            },
            vec![("Member", "member")],
            serde_json::json!([]),
        ),
        "long" => (
            if ar {
                "مريم بن عبد الرحمان طالبي"
            } else {
                "Meriem Ben Abderrahmane Talbi"
            },
            vec![
                ("External relations", "external_relations"),
                ("Media team", "media_team"),
                ("Head of logistics", "head_of_logistics"),
                ("Mentor", "mentor"),
            ],
            serde_json::json!([{ "kind": "linkedin", "value": "linkedin.com/in/amina-belkacem" }]),
        ),
        _ => (
            if ar {
                "أمينة بلقاسم"
            } else {
                "Amina Belkacem"
            },
            vec![
                ("Media team", "media_team"),
                ("Vice president", "vice_president"),
            ],
            serde_json::json!([{ "kind": "linkedin", "value": "linkedin.com/in/amina-belkacem" }]),
        ),
    };
    let profile: PublicProfile = serde_json::from_value(serde_json::json!({
        "id": "p2", "full_name": name, "level": "L3", "since": "2025-10-01",
        "titles": titles.iter().map(|(n, b)| serde_json::json!({ "name": n, "builtin": b })).collect::<Vec<_>>(),
        "contacts": contacts, "admin_view": state == "admin",
        "badges": [],
        "results": if state == "full" {
            serde_json::json!([{ "id": "r0", "event": "Roboko 2026", "result": "1st place", "day": "2026-11-21", "part": "Electronics" },
                { "id": "r1", "event": "A 3-phase inverter for a small electric kart", "day": "2026-01-01", "work": "bachelor" }])
        } else {
            serde_json::json!([])
        },
        "answers": if state == "about" { serde_json::json!([
            { "key": "likes", "kind": "multi_choice", "label": { "en": "What do you want to learn?", "fr": "Que veux-tu apprendre ?", "ar": "ماذا تريد أن تتعلم؟" },
              "options": [{ "value": "pcb", "en": "PCB design", "fr": "Conception de PCB", "ar": "تصميم الدارات المطبوعة" },
                          { "value": "code", "en": "Programming", "fr": "Programmation", "ar": "البرمجة" }], "value": ["pcb", "code"] },
            { "key": "about", "kind": "long_text", "label": { "en": "About you", "fr": "Sur toi", "ar": "عنك" },
              "value": match ui.lang.get_untracked() {
                Lang::Ar => "أحب الروبوتات والدارات الصغيرة، وأساعد في ورشات KiCad.",
                Lang::Fr => "J’aime les robots et les petits circuits, et j’aide aux ateliers KiCad.",
                _ => "I like robots and small boards, and I help at the KiCad workshops.",
              } },
            { "key": "cv", "kind": "file", "label": { "en": "Your CV", "fr": "Ton CV", "ar": "سيرتك الذاتية" },
              "value": { "id": "f1", "name": "amina-cv.pdf", "mime": "application/pdf", "size": 180000 } }
        ]) } else { serde_json::json!([]) },
        "stars": match state.as_str() {
            "little" => serde_json::json!(null),
            "board" => serde_json::json!(["2026-12-01"]),
            _ => serde_json::json!(["2026-12-01", "2026-11-25", "2026-11-09"]),
        },
    }))
    .unwrap();
    // P8.01: Amina's five, as Figma draws them on a profile.
    let mut profile = profile;
    if state == "badges" {
        profile.badges = crate::debug::badges_had(ui.lang.get_untracked());
    }
    provide_context(crate::debug::badge_marks());
    let st = match state.as_str() {
        "loading" => ProfileState::Loading,
        "notfound" => ProfileState::NotFound,
        "error" => ProfileState::Error("D-503".into()),
        _ => ProfileState::Ready(Box::new(profile)),
    };
    let st = StoredValue::new(st);
    let nothing = Callback::new(|_| ());
    let screen = move |phone: bool| {
        view! {
            <PublicProfileScreen state=Signal::stored(st.get_value()) photo=Signal::stored(None::<String>)
                phone=phone on_retry=nothing on_back=nothing
                on_admin_view=Callback::new(|_: String| ()) on_share=nothing on_file=Callback::new(|_: String| ()) />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_a_phone_number() {
        assert_eq!(spaced_phone("0661085217"), "0661 08 52 17");
        assert_eq!(spaced_phone("+213661085217"), "0661 08 52 17");
        assert_eq!(spaced_phone("+33612345678"), "+33612345678");
    }

    #[test]
    fn shows_each_contact_kind() {
        let c = |k: &str, v: &str| {
            contact_shown(&PublicContact {
                kind: k.into(),
                value: v.into(),
            })
        };
        assert_eq!(c("telegram", "abdallah_attia").0, "@abdallah_attia");
        assert_eq!(
            c("telegram", "abdallah_attia").1,
            "https://t.me/abdallah_attia"
        );
        assert_eq!(c("email", "a@b.dz").1, "mailto:a@b.dz");
        assert_eq!(
            c("linkedin", "linkedin.com/in/x").1,
            "https://linkedin.com/in/x"
        );
    }
}
