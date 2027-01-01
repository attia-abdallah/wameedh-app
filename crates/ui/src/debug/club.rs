//! Debug addresses of Club (P6.01), About Wameedh (P6.02) and the first-year guide (P6.17):
//! Figma's board of 2026 to 2027 and its two videos.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::club::{About as AboutPage, Guide as GuidePage, Seat, Words, Written};
use wameedh_supa::text::{Block, Piece, Site};

use crate::app::Ui;
use crate::screens::about::{About, AboutActs};
use crate::screens::club::{Club, ClubActs, ClubPage, ClubRows};
use crate::screens::club_text::{ClubTextForm, ClubTextPage, words};
use crate::screens::guide::{Guide, GuideActs};
use crate::screens::media::Thumbs;
use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who as Reader, use_pc};
use crate::shared::load::Load;

fn nothing<T: 'static>() -> Callback<T> {
    Callback::new(|_| ())
}

fn board(lang: Lang) -> Vec<Seat> {
    let ar = lang == Lang::Ar;
    [
        (
            "Abdallah Attia",
            "عبد الله عطية",
            "President",
            "Président",
            "الرئيس",
        ),
        (
            "Nour Hamidi",
            "نور حميدي",
            "Vice-president",
            "Vice-président",
            "نائب الرئيس",
        ),
        (
            "Rania Saidi",
            "رانيا سعيدي",
            "Media head",
            "Responsable médias",
            "مسؤول الإعلام",
        ),
        (
            "Yacine Ouali",
            "ياسين والي",
            "Head of projects",
            "Responsable projets",
            "مسؤول المشاريع",
        ),
        (
            "Meriem Talbi",
            "مريم طالبي",
            "External relations",
            "Relations extérieures",
            "العلاقات الخارجية",
        ),
        (
            "Ayoub Bensalem",
            "أيوب بن سالم",
            "Logistics",
            "Logistique",
            "اللوجستيك",
        ),
    ]
    .iter()
    .enumerate()
    .map(|(i, (n, na, t, f, a))| Seat {
        id: i.to_string(),
        name: if ar { na } else { n }.to_string(),
        title: t.to_string(),
        builtin: None,
        fr: Some(f.to_string()),
        ar: Some(a.to_string()),
    })
    .collect()
}

fn clip(lang: Lang, room: bool) -> Block {
    let name = match (room, lang) {
        (false, Lang::En) => "Wameedh in two minutes",
        (false, Lang::Fr) => "Wameedh en deux minutes",
        (false, Lang::Ar) => "وميض في دقيقتين",
        (true, Lang::En) => "From the main gate to the club room",
        (true, Lang::Fr) => "De l’entrée principale au local du club",
        (true, Lang::Ar) => "من الباب الرئيسي إلى قاعة النادي",
    };
    Block::Clip {
        at: Site::Youtube,
        id: if room { "debugroom00" } else { "debugclub00" }.into(),
        name: Some(name.into()),
    }
}

/// The debug album's pictures, by their number in Figma.
fn thumbs() -> Thumbs {
    let urls = RwSignal::new(std::collections::HashMap::new());
    let want = Callback::new(move |id: String| {
        let bytes: &[u8] = match id.as_str() {
            "a" => include_bytes!("../../assets/debug-media/01.jpg"),
            _ => include_bytes!("../../assets/debug-media/circuit.jpg"),
        };
        let u = crate::screens::public_profile::bytes_url(bytes).unwrap_or_default();
        urls.update(|m| {
            m.insert(id, u);
        });
    });
    Thumbs { urls, want }
}

#[component]
pub fn ClubPreview(state: String, of: ClubPage) -> impl IntoView {
    let state: &'static str = state.leak();
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let lang = ui.lang.get_untracked();
    let visitor = state == "visitor";
    let results = super::achievements::rows(lang);
    let edits = !visitor && !matches!(state, "member" | "full");
    let part = match state {
        "what" => Some("what"),
        "why" => Some("why"),
        "when" | "edit" | "addvideo" | "notvideo" | "notsaved" | "offlineedit" | "notitle" => {
            Some("when")
        }
        "videos" | "novideos" | "novideo" | "edited" => Some("videos"),
        _ => match of {
            ClubPage::Guide(_) if state == "pc" => Some("videos"),
            _ => None,
        },
    };
    let pictures: Vec<String> = ["a", "b", "c", "d", "e", "f"]
        .iter()
        .take(if pc.get_untracked() { 6 } else { 3 })
        .map(|s| s.to_string())
        .collect();
    let long = (state == "long").then(|| {
        let p = words(lang, None, "what").body;
        Written::from([(
            lang.tag().to_string(),
            Words {
                title: None,
                body: words(lang, None, "about")
                    .body
                    .into_iter()
                    .chain(p)
                    .collect(),
            },
        )])
    });
    let about = RwSignal::new(match state {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(AboutPage {
            edits,
            text: long.unwrap_or_default(),
            year: 2026,
            pictures: pictures.clone(),
            board: board(lang),
        }),
    });
    let videos = Written::from([(
        lang.tag().to_string(),
        Words {
            title: None,
            body: vec![clip(lang, false), clip(lang, true)],
        },
    )]);
    let guide = RwSignal::new(match state {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(GuidePage {
            edits,
            parts: if state == "novideo" {
                Default::default()
            } else {
                [("videos".to_string(), videos)].into()
            },
        }),
    });
    let form = ClubTextForm::new();
    let writes = matches!(
        state,
        "edit" | "addvideo" | "notvideo" | "notsaved" | "offlineedit" | "notitle" | "editabout"
    );
    if writes {
        if of == ClubPage::About {
            form.start(lang, "about", words(lang, None, "about"), pictures);
        } else {
            let mut w = words(lang, None, "when");
            for b in &mut w.body {
                if let Block::P { c } = b {
                    linked(c);
                }
            }
            w.body.push(clip(lang, true));
            form.start(lang, "when", w, vec![]);
        }
        if state == "notsaved" {
            form.failed.set(Some("D-500".into()));
        }
    }
    let offline = matches!(state, "offline" | "offlineedit");
    let page = RwSignal::new(of);
    let at = RwSignal::new((state == "offline").then(|| "10:12".to_string()));
    let person = Signal::derive(move || (!visitor).then(nothing::<(String, String)>));
    let thumbs = thumbs();
    let one = move |phone: bool| {
        if writes {
            let start = match state {
                "addvideo" => Some("add-video"),
                "notvideo" => Some("not-a-video"),
                _ => None,
            };
            return view! {
                <ClubTextPage form=form phone=phone thumbs=thumbs offline=offline on_save=nothing() on_back=nothing() start=start />
            }
            .into_any();
        }
        match of {
            ClubPage::Guide(_) => {
                let acts = GuideActs {
                    back: nothing(),
                    open: nothing(),
                    edit: nothing(),
                    retry: nothing(),
                };
                view! { <Guide state=guide part=Signal::stored(part) acts=acts phone=phone offline=offline loaded_at=at /> }
                    .into_any()
            }
            ClubPage::List | ClubPage::Achievements => super::achievements::beside(state, phone),
            ClubPage::MemberWorks => super::member_works::beside(state, phone),
            _ => {
                let acts = AboutActs {
                    back: nothing(),
                    retry: nothing(),
                    edit: nothing(),
                    person,
                    boards: nothing(),
                };
                let held = match state {
                    "down" => Some("down"),
                    "flash" => Some("flash"),
                    _ => None,
                };
                view! { <About state=about thumbs=thumbs acts=acts phone=phone offline=offline loaded_at=at held=held /> }
                    .into_any()
            }
        }
    };
    let rows = ClubRows {
        signed_in: Signal::stored(!visitor),
        meetings: Signal::stored(!visitor),
        members: Signal::stored(!visitor),
        components: Signal::stored(true),
        components_open: Signal::stored(false),
        latest: Signal::stored(results.first().cloned()),
        results: Signal::stored(results.len()),
        works: Signal::stored(3),
        cover: crate::screens::media::debug_thumbs(),
    };
    let acts = ClubActs {
        open: nothing(),
        meetings: nothing(),
        components: nothing(),
        alumni: nothing(),
        inbox: nothing(),
    };
    let home = move |phone: bool| {
        view! {
            <Club page=page rows=rows acts=acts phone=phone inbox=RwSignal::new(if visitor { 0 } else { 3 })
                beside=ViewFn::from(move || one(false)) />
        }
    };
    let phone = move || {
        if of != ClubPage::List {
            return view! { <div class="edit-phone"><div class="pj pj-paged">{one(true)}</div></div> }
                .into_any();
        }
        view! {
            <PhoneShell who=Signal::stored(if visitor { Reader::Visitor } else { Reader::PowerHolder }) selected=RwSignal::new(TabId::Club)
                inbox=RwSignal::new(3) offline=false bare=true on_inbox=nothing() on_search=nothing()>
                {home(true)}
            </PhoneShell>
        }
        .into_any()
    };
    let tools = if visitor {
        vec![]
    } else {
        vec![
            Tool::People,
            Tool::WorkshopManagement,
            Tool::CheckIn,
            Tool::Media,
            Tool::Logistics,
        ]
    };
    view! {
        <Show when=move || pc.get() fallback=phone>
            <PcShell expanded=RwSignal::new(true) tools=Signal::stored(tools.clone()) selected=RwSignal::new("club")>
                {if of == ClubPage::Achievements && super::achievements::alone(state) {
                    view! { <div class="pj pc-main pj-pc">{one(false)}</div> }.into_any()
                } else {
                    home(false).into_any()
                }}
            </PcShell>
        </Show>
    }
}

/// "Telegram" as a link, as the page being written shows it.
fn linked(c: &mut Vec<Piece>) {
    let Some(k) = c.iter().position(|p| p.t.contains("Telegram")) else {
        return;
    };
    let p = c.remove(k);
    if let Some((a, b)) = p.t.split_once("Telegram") {
        let bit = |t: &str| Piece {
            t: t.into(),
            ..Piece::default()
        };
        let link = Piece {
            href: Some("https://t.me/wameedh_club".into()),
            ..bit("Telegram")
        };
        for (i, x) in [bit(a), link, bit(b)].into_iter().enumerate() {
            c.insert(k + i, x);
        }
    }
}
