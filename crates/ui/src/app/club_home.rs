//! Club (P6.01): the tab and what it opens: past boards (P0.38), About Wameedh (P6.02), the
//! first-year guide (P6.17) and the page that writes them. Members and News have their own. What was read is kept on the
//! device, to show offline. Components (P9.10) and the meetings have their own sections.

use super::{Nav, Route, Screen, achievements, calendar, club, logistics, meetings, members, news};
use crate::controls::PressedAgain;
use crate::screens::about::{About, AboutActs};
use crate::screens::club::{Club, ClubActs, ClubPage, ClubRows};
use crate::screens::club_text::{ClubTextForm, ClubTextPage, words};
use crate::screens::guide::{Guide, GuideActs};
use crate::screens::media::Thumbs;
use crate::screens::past_boards::{BoardsState, PastBoards};
use crate::screens::shell::TabId;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::names::OpensPerson;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::club::{About as AboutPage, Guide as GuidePage, Words};
use wameedh_supa::text::ready;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub page: RwSignal<ClubPage>,
    /// On a phone, a page over the tab: no tab bar under it.
    pub paged: Signal<bool>,
    pub screen: Screen,
    /// Opens one of its pages, in Club already.
    pub open: Callback<ClubPage>,
}

/// The pages that have their own sections.
#[derive(Clone, Copy)]
pub struct Pages {
    pub achievements: achievements::Section,
    pub members: members::Section,
    pub news: news::Section,
    pub calendar: calendar::Section,
}

pub fn start(
    nav: Nav,
    club: club::Section,
    components: logistics::components::PublicList,
    meetings: meetings::Section,
    pages: Pages,
    page: RwSignal<ClubPage>,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        route,
        tab,
        ui,
        ..
    } = nav;
    let Pages {
        achievements,
        members,
        news,
        calendar,
    } = pages;
    let boards = RwSignal::new(BoardsState::Loading);
    let about = RwSignal::new(Load::<AboutPage>::Loading);
    let about_at = RwSignal::new(None::<String>);
    let guide = RwSignal::new(Load::<GuidePage>::Loading);
    let guide_at = RwSignal::new(None::<String>);
    let form = ClubTextForm::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let whose = move || untrack(user).unwrap_or_else(|| "visitor".into());

    // Reading ----------------------------------------------------------------------
    let load_boards = move || {
        account.read_kept(
            boards,
            "past_boards".into(),
            || true,
            async |supa, s| supa.past_boards(&s).await,
        );
    };
    let load_about = move || {
        read(
            account,
            about,
            about_at,
            "about",
            whose(),
            whose,
            async |supa, s| supa.about_page(s.as_ref()).await,
        );
    };
    let load_guide = move || {
        read(
            account,
            guide,
            guide_at,
            "guide",
            whose(),
            whose,
            async |supa, s| supa.club_guide(s.as_ref()).await,
        );
    };
    let in_club = Memo::new(move |_| {
        if pc.get() {
            pc_section.get() == "club"
        } else {
            tab.get() == TabId::Club
        }
    });
    // What shows now: on PC, the achievements stand beside the list until something is chosen.
    let shows = Memo::new(move |_| {
        let here = in_club.get() && route.with(|r| *r == Route::Tabs);
        let chosen = match page.get() {
            ClubPage::List if pc.get() => ClubPage::Achievements,
            p => p,
        };
        (here && components.open.with(Option::is_none)).then_some(chosen)
    });
    // Read each time it opens, when somebody signs in or out, and when the connection is back.
    Effect::new(
        move |was: Option<(Option<ClubPage>, Option<String>, bool)>| {
            let now = (shows.get(), user(), offline.get());
            if was.as_ref().is_some_and(|w| w.1 != now.1) {
                boards.set(Load::Loading);
                about.set(Load::Loading);
                guide.set(Load::Loading);
            }
            // From one part of the guide to another, nothing is read again.
            let guide_to_guide = matches!(
                (&was, &now.0),
                (Some((Some(ClubPage::Guide(_)), u, o)), Some(ClubPage::Guide(_))) if *u == now.1 && *o == now.2
            );
            // The list has the latest result and how many there are.
            if now.0.is_some() && !matches!(now.0, Some(ClubPage::Guide(_))) {
                achievements.load.run(());
            }
            // Whether the list of members is for them is asked too.
            if now.0.is_some() && now.1.is_some() && !guide_to_guide {
                members.load.run(());
            }
            match now.0 {
                Some(ClubPage::Boards) if now.1.is_some() => load_boards(),
                Some(ClubPage::About) => load_about(),
                Some(ClubPage::News) => news.load.run(()),
                Some(ClubPage::Calendar) if now.1.is_some() => calendar.load.run(()),
                Some(ClubPage::Guide(_)) if !guide_to_guide => load_guide(),
                _ => {}
            }
            now
        },
    );
    // Another section closes what was open in it.
    Effect::new(move |_| {
        if !in_club.get() {
            page.set(ClubPage::List);
            achievements.one.set(None);
        }
    });

    // About's pictures: a visitor's too.
    let asked = StoredValue::new(std::collections::HashSet::<String>::new());
    let urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let thumbs = Thumbs {
        urls,
        want: Callback::new(move |id: String| {
            if !asked
                .try_update_value(|a| a.insert(id.clone()))
                .unwrap_or(false)
            {
                return;
            }
            leptos::task::spawn_local(async move {
                let session = account.session.get_untracked();
                let got = match crate::session::supa() {
                    Some(supa) => supa.about_picture(session.as_ref(), &id).await.ok(),
                    None => None,
                };
                match got.and_then(|b| crate::screens::public_profile::bytes_url(&b)) {
                    Some(u) => urls.update(|m| {
                        m.insert(id, u);
                    }),
                    // Asked again the next time the page opens.
                    None => asked.update_value(|a| {
                        a.remove(&id);
                    }),
                }
            });
        }),
    };

    // Writing -----------------------------------------------------------------------
    let edit = move |what: &'static str| {
        let lang = ui.lang.get_untracked();
        let (now, pictures) = if what == "about" {
            about.with_untracked(|a| match a {
                Load::Ready(a) => (words(lang, Some(&a.text), what), a.pictures.clone()),
                _ => Default::default(),
            })
        } else {
            guide.with_untracked(|g| match g {
                Load::Ready(g) => (words(lang, g.parts.get(what), what), Vec::new()),
                _ => Default::default(),
            })
        };
        form.start(lang, what, now, pictures);
    };
    let save = Callback::new(move |()| {
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let what = form.page.get_untracked();
        let (said, chosen) = untrack(move || (form.words_changed(), form.pictures_changed()));
        let text = Words {
            title: (what != "about").then(|| form.title.get_untracked().trim().to_string()),
            body: ready(form.body.get_untracked()),
        };
        let pictures = form.pictures.get_untracked();
        leptos::task::spawn_local(async move {
            let done: Result<(), ErrorCode> = async {
                let (supa, s) = account.server()?;
                if said {
                    let lang = form.lang.get_untracked().tag();
                    supa.save_club_text(&s, what, lang, &text).await?;
                    form.words_kept();
                }
                if chosen {
                    supa.save_about_pictures(&s, &pictures).await?;
                }
                Ok(())
            }
            .await;
            form.saving.set(false);
            match done {
                Ok(()) => {
                    form.open.set(false);
                    if what == "about" {
                        load_about();
                    } else {
                        load_guide();
                    }
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });

    // Opening -----------------------------------------------------------------------
    let open = Callback::new(move |p: ClubPage| {
        components.open.set(None);
        achievements.one.set(None);
        if p != ClubPage::Members {
            members.look.clear();
        }
        if p != ClubPage::Calendar {
            calendar.look.clear();
        }
        page.set(p);
    });
    // Members and News take the whole page on PC: Club again brings its list.
    provide_context(PressedAgain(Callback::new(move |id| {
        if id == "club" {
            open.run(ClubPage::List);
        }
    })));
    let opens = use_context::<OpensPerson>();
    let person = Signal::derive(move || account.signed_in().then(|| opens.map(|o| o.0)).flatten());
    let rows = ClubRows {
        signed_in: Signal::derive(move || account.signed_in()),
        meetings: meetings.any,
        members: members.seen,
        components: components.seen,
        latest: achievements.latest,
        results: achievements.count,
        works: achievements.works,
        cover: achievements.shots.large,
        components_open: Signal::derive(move || components.open.with(Option::is_some)),
    };
    let acts = ClubActs {
        open,
        meetings: meetings.open,
        components: Callback::new(move |()| components.open.set(Some(false))),
        alumni: Callback::new(move |()| route.set(Route::Alumni)),
        inbox: nav.to_inbox,
    };
    let about_acts = AboutActs {
        back: Callback::new(move |()| page.set(ClubPage::List)),
        retry: Callback::new(move |()| {
            about.set(Load::Loading);
            load_about();
        }),
        edit: Callback::new(move |()| edit("about")),
        person,
        boards: Callback::new(move |()| page.set(ClubPage::Boards)),
    };
    let guide_acts = GuideActs {
        back: Callback::new(move |()| {
            page.update(|p| {
                *p = match p {
                    ClubPage::Guide(Some(_)) => ClubPage::Guide(None),
                    _ => ClubPage::List,
                }
            })
        }),
        open: Callback::new(move |p| page.set(ClubPage::Guide(Some(p)))),
        edit: Callback::new(edit),
        retry: Callback::new(move |()| {
            guide.set(Load::Loading);
            load_guide();
        }),
    };
    let part = Signal::derive(move || match page.get() {
        ClubPage::Guide(p) => p,
        _ => None,
    });
    // Which page is drawn: from one part of the guide to another, the same one stays.
    let drawn = Memo::new(move |_| {
        if form.open.get() {
            return 0;
        }
        match page.get() {
            _ if !pc.get() && components.open.with(Option::is_some) => 1,
            _ if components.open.with(Option::is_some) => 2,
            ClubPage::Boards => 3,
            ClubPage::Guide(_) => 4,
            ClubPage::List if !pc.get() => 1,
            ClubPage::About => 5,
            ClubPage::MemberWorks => 7,
            ClubPage::Members => 8,
            ClubPage::News => 9,
            ClubPage::Calendar => 10,
            _ => 6,
        }
    });
    let one = move |phone: bool| {
        match drawn.get() {
        0 => {
            let changed =
                Signal::derive(move || form.words_changed() || form.pictures_changed());
            let leaving = Leaving::page(form.open, changed, form.saving.into());
            let said =
                move |k: &'static str| Signal::derive(move || crate::i18n::t(ui.lang.get(), k, None));
            view! {
                <ClubTextPage form=form phone=phone thumbs=thumbs offline=offline on_save=save on_back=leaving.close() />
                <LeaveQuestion leaving=leaving title=said("rce-leave") stay=said("rce-stay") />
            }
            .into_any()
        }
        1 => ().into_any(),
        2 => components.screen.run(false),
        3 => {
            let d = js_sys::Date::new_0();
            let today = (d.get_full_year() as i32, d.get_month() + 1);
            let retry = Callback::new(move |_| {
                boards.set(Load::Loading);
                load_boards();
            });
            if phone {
                let back = Callback::new(move |_| page.set(ClubPage::List));
                view! { <PastBoards state=boards phone=true today=today on_retry=retry on_open=club.open_public on_back=back /> }
                    .into_any()
            } else {
                view! { <PastBoards state=boards phone=false today=today on_retry=retry on_open=club.open_public /> }
                    .into_any()
            }
        }
        4 => view! { <Guide state=guide part=part acts=guide_acts phone=phone offline=offline loaded_at=guide_at /> }
            .into_any(),
        5 => view! { <About state=about thumbs=thumbs acts=about_acts phone=phone offline=offline loaded_at=about_at /> }
            .into_any(),
        7 => achievements.works_screen.run(phone),
        8 => members.screen.run(phone),
        9 => news.screen.run(phone),
        10 => calendar.screen.run(phone),
        _ => achievements.screen.run(phone),
    }
    };
    let screen = move |phone: bool| {
        let home = move || {
            view! { <Club page=page rows=rows acts=acts phone=phone inbox=nav.inbox beside=ViewFn::from(move || one(false)) /> }
                .into_any()
        };
        if !phone {
            // Writing a result takes the whole page.
            let alone = Memo::new(move |_| {
                achievements.writing.get()
                    && matches!(page.get(), ClubPage::List | ClubPage::Achievements)
                    && components.open.with(Option::is_none)
            });
            // These have their own two panes (405:95964, 406:129556, 411:98805).
            let own = Memo::new(move |_| {
                let p = page.get();
                let of = matches!(p, ClubPage::Members | ClubPage::News | ClubPage::Calendar);
                (of && components.open.with(Option::is_none)).then_some(p)
            });
            return (move || {
                if let Some(p) = own.get() {
                    match p {
                        ClubPage::News => news.screen.run(false),
                        ClubPage::Calendar => calendar.screen.run(false),
                        _ => members.screen.run(false),
                    }
                } else if alone.get() {
                    view! { <div class="pj pc-main pj-pc">{achievements.screen.run(false)}</div> }
                        .into_any()
                } else {
                    home()
                }
            })
            .into_any();
        }
        (move || match drawn.get() {
            1 => home(),
            _ => view! { <div class="pj pj-paged">{one(true)}</div> }.into_any(),
        })
        .into_any()
    };
    Section {
        page,
        paged: Signal::derive(move || form.open.get() || page.get() != ClubPage::List),
        screen: Callback::new(screen),
        open,
    }
}

/// Reads a page everyone may read, with the copy kept for `who`; what shows stays when it
/// can't be read again.
pub(super) fn read<T>(
    account: crate::session::Account,
    into: RwSignal<Load<T>>,
    at: RwSignal<Option<String>>,
    name: &'static str,
    who: String,
    whose: impl Fn() -> String + 'static,
    ask: impl AsyncFnOnce(Supa, Option<Session>) -> Result<T, ErrorCode> + 'static,
) where
    T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
{
    leptos::task::spawn_local(async move {
        let got = match crate::session::supa() {
            Some(supa) => ask(supa, account.session.get_untracked()).await,
            None => Err(ErrorCode::D503),
        };
        if whose() != who {
            return;
        }
        let failed = got.is_err();
        let key = format!("wameedh.{name}.{who}");
        let new = shown_or_kept(got, &key);
        if matches!(new, Load::Error(_)) && into.with_untracked(|s| matches!(s, Load::Ready(_))) {
            return;
        }
        at.set(
            failed
                .then(|| kept::<serde_json::Value>(&key).map(|k| k.1))
                .flatten(),
        );
        into.set(new);
    });
}
