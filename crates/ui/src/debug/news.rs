//! Debug addresses of News (P6.23): Figma's posts of autumn 2026.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::news::{News as Page, Post};
use wameedh_supa::text::{Block, Piece};

use super::achievements::nothing;
use crate::app::Ui;
use crate::controls::TextFiles;
use crate::screens::news::{News, NewsActs, NewsForm, NewsFormPage, NewsState};
use crate::screens::shell::{PcShell, Tool, use_pc};
use crate::screens::task_words::say;
use crate::screens::video::Originals;
use crate::shared::load::Load;

fn of(lang: Lang, said: [&str; 3]) -> String {
    let [en, fr, ar] = said;
    match lang {
        Lang::En => en,
        Lang::Fr => fr,
        Lang::Ar => ar,
    }
    .to_string()
}

fn bit(t: String) -> Vec<Piece> {
    vec![Piece {
        t,
        ..Piece::default()
    }]
}

fn posts(lang: Lang) -> Vec<Post> {
    let p = |said| Block::P {
        c: bit(of(lang, said)),
    };
    let days = [
        [
            "Day 1: GPIO and timers",
            "Jour 1 : GPIO et timers",
            "اليوم 1: المنافذ والمؤقتات",
        ],
        [
            "Day 2: sensors and soldering",
            "Jour 2 : capteurs et soudure",
            "اليوم 2: الحساسات واللحام",
        ],
        [
            "Day 3: your own small project",
            "Jour 3 : ton propre petit projet",
            "اليوم 3: مشروعك الصغير",
        ],
    ];
    let apply = Block::P {
        c: vec![Piece {
            href: Some("https://app.wameedh.tech/w/embedded-systems".into()),
            t: of(
                lang,
                [
                    "Apply in Workshops",
                    "Postuler dans Ateliers",
                    "قدّم في الورشات",
                ],
            ),
            ..Piece::default()
        }],
    };
    let bodies = [
        vec![p([
            "Nour’s line follower finished in 41.2 s, two seconds ahead of the next robot.",
            "Le suiveur de ligne Nour a fini en 41,2 s, deux secondes avant le robot suivant.",
            "أنهى متتبع الخط نور السباق في 41.2 ثانية، قبل الروبوت التالي بثانيتين.",
        ])],
        vec![
            p([
                "Three sessions on Sun 14, Mon 15 and Tue 16 Dec, 10:00, room B12. 24 seats.",
                "Trois séances les dim. 14, lun. 15 et mar. 16 déc., 10:00, salle B12. 24 places.",
                "ثلاث جلسات أيام الأحد 14 والإثنين 15 والثلاثاء 16 ديسمبر، 10:00، القاعة B12. 24 مقعدًا.",
            ]),
            Block::Ul {
                items: days.map(|d| bit(of(lang, d))).to_vec(),
            },
            Block::Picture {
                file: "1".into(),
                name: None,
                gif: false,
            },
            apply,
        ],
    ];
    let titles = [
        (
            [
                "Roboko 2026: first place",
                "Roboko 2026 : première place",
                "روبوكو 2026: المركز الأول",
            ],
            "2026-12-07",
        ),
        (
            [
                "Embedded Systems opens Sunday",
                "Systèmes embarqués ouvre dimanche",
                "الأنظمة المدمجة تبدأ الأحد",
            ],
            "2026-12-04",
        ),
        (
            [
                "New 3D printer in the club room",
                "Nouvelle imprimante 3D au local",
                "طابعة ثلاثية الأبعاد جديدة في قاعة النادي",
            ],
            "2026-12-01",
        ),
        (
            [
                "KiCad workshop: 31 came",
                "Atelier KiCad : 31 présents",
                "ورشة KiCad: حضر 31",
            ],
            "2026-11-28",
        ),
        (
            [
                "The year’s plan is posted",
                "Le plan de l’année est publié",
                "نُشرت خطة السنة",
            ],
            "2026-11-20",
        ),
        (
            [
                "Roboko team announced",
                "L’équipe Roboko annoncée",
                "الإعلان عن فريق روبوكو",
            ],
            "2026-11-12",
        ),
        (
            [
                "Welcome day 2026",
                "Journée d’accueil 2026",
                "يوم الترحيب 2026",
            ],
            "2026-10-05",
        ),
    ];
    let mut bodies = bodies.into_iter();
    titles
        .into_iter()
        .enumerate()
        .map(|(k, (title, day))| Post {
            id: k.to_string(),
            title: of(lang, title),
            day: day.into(),
            body: bodies.next().unwrap_or_default(),
            picture: (k == 0).then(|| "16".into()),
            see: Some("anyone".into()),
        })
        .collect()
}

#[component]
pub fn NewsPreview(state: String) -> impl IntoView {
    let state: &'static str = state.leak();
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let lang = ui.lang.get_untracked();
    let edits = matches!(
        state,
        "power" | "powermembers" | "posted" | "postedmembers" | "deleted"
    );
    let mut all = posts(lang);
    match state {
        "powermembers" => all[0].see = Some("members".into()),
        // Figma's: the new one is the first of the list.
        "posted" | "postedmembers" | "deleted" => {
            all.remove(0);
        }
        "empty" => all.clear(),
        "long" => {
            let words = "Roboko 2026 ".repeat(9);
            all[0].title = words.clone();
            all[1].title = words;
        }
        _ => {}
    }
    let second = posts(lang).swap_remove(1);
    let all = StoredValue::new(match state {
        "loading" => NewsState::Loading,
        "error" => Load::Error("D-500".into()),
        _ => Load::Ready(Page {
            edits,
            posts: all,
            ..Page::default()
        }),
    });
    let files = TextFiles {
        shown: crate::screens::media::debug_thumbs(),
        originals: Originals { url: nothing() },
        send: nothing(),
        from_link: nothing(),
        limits: Signal::stored(Default::default()),
        going: RwSignal::new(0),
        failed: RwSignal::new(None),
    };
    let form = NewsForm::new();
    if state.starts_with("write") || state.starts_with("edit") || state == "notposted" {
        let mut p = second;
        p.picture = Some("1".into());
        p.body.truncate(1);
        let there = state.starts_with("edit");
        if state == "writenew" || state == "writenotitle" {
            form.start(None, "n".into());
        } else {
            form.start(Some(p), "n".into());
        }
        form.there.set(there);
        form.saving.set(state == "writesaving");
        form.choosing.set(state == "writepicture");
        if state == "writesending" {
            form.coming.set(Some(40));
        }
        form.failed.set(match state {
            "notposted" => Some("D-503".into()),
            "editnotsaved" => Some("D-500".into()),
            _ => None,
        });
    }
    let offline = Signal::stored(matches!(state, "offline" | "writeoffline"));
    let open = match state {
        "open" => Some("1"),
        "older" => Some("6"),
        // On PC Figma shows the second one open.
        "full" | "power" if pc.get_untracked() => Some("1"),
        _ => None,
    };
    let open = RwSignal::new(open.map(str::to_string));
    let posted = RwSignal::new(match state {
        "posted" => Some(("1".to_string(), true)),
        "postedmembers" => Some(("1".to_string(), false)),
        _ => None,
    });
    let at = (state == "offline").then(|| "2026-12-07 21:40".to_string());
    let note = move || {
        (state == "deleted").then(|| {
            let name = of(lang, ["Roboko 2026: first place", "Roboko 2026 : première place", "روبوكو 2026: المركز الأول"]);
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <crate::icons::IconView icon=crate::icons::Icon::Check size=18 />
                    <span>{say(lang, "ach-deleted", [("name", name)])} " " <button type="button" class="link-button t-label">{crate::i18n::t(lang, "settings-undo", None)}</button></span>
                </p>
            }
        })
    };
    let acts = NewsActs {
        back: nothing(),
        retry: nothing(),
        write: nothing(),
        delete: nothing(),
    };
    let one = StoredValue::new(move |phone: bool| {
        if form.open.get_untracked() {
            let page = view! { <NewsFormPage form=form files=files phone=phone offline=offline on_save=nothing() on_back=nothing() on_picture=nothing() /> };
            return if phone {
                page.into_any()
            } else {
                view! { <div class="pj pc-main pj-pc">{page}</div> }.into_any()
            };
        }
        view! {
            <News state=Signal::derive(move || all.get_value()) loaded_at=Signal::stored(at.clone()) open=open posted=posted
                note=ViewFn::from(note) files=files today="2026-12-08".to_string() phone=phone offline=offline acts=acts />
        }
        .into_any()
    });
    let phone = move || view! { <div class="edit-phone"><div class="pj pj-paged">{one.with_value(|o| o(true))}</div></div> };
    let tools = vec![
        Tool::People,
        Tool::WorkshopManagement,
        Tool::CheckIn,
        Tool::Media,
        Tool::Logistics,
    ];
    view! {
        <Show when=move || pc.get() fallback=phone>
            <PcShell expanded=RwSignal::new(true) tools=Signal::stored(tools.clone()) selected=RwSignal::new("club")>
                {one.with_value(|o| o(false))}
            </PcShell>
        </Show>
    }
}
