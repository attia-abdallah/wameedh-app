//! The club's calendar (P6.24): the coming weeks, what stands beside them on PC, and the way
//! to each one's own page.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::calendar::{Calendar as Page, Item, Kind};
use wameedh_supa::meetings::Page as MeetingPage;

use super::club_home::read;
use super::{Nav, Screen};
use crate::addresses::{Learn, Place};
use crate::pdf;
use crate::screens::calendar::{Calendar, CalendarActs, Look, table};
use crate::screens::club::ClubPage;
use crate::shared::export::save_pdf;
use crate::shared::kept::shown_or_kept;
use crate::shared::load::Load;
use wameedh_core::ErrorCode;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub load: Callback<()>,
    pub look: Look,
    /// Where to go next, for the section that knows every address.
    pub go: RwSignal<Option<Place>>,
    pub screen: Screen,
}

/// The page something has.
pub fn place_of(i: &Item) -> Option<Place> {
    let id = i.id.clone();
    let workshop = || i.slug.clone().or_else(|| i.workshop.clone());
    Some(match i.kind {
        Kind::Session if i.mine && !i.gives => Place::Learning(workshop()?, Learn::Session(id)),
        Kind::Session => Place::Workshop(workshop()?),
        Kind::Meeting => Place::Meeting(id),
        Kind::Task => Place::Task(id),
        Kind::ProjectTask => Place::ProjectTask(i.project.clone()?, id),
        Kind::WorkshopTask => Place::Learning(workshop()?, Learn::Task(id)),
        Kind::Period => return None,
    })
}

pub fn start(nav: Nav, club: RwSignal<ClubPage>) -> Section {
    let Nav {
        account,
        offline,
        pc,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(Load::<Page>::Loading);
    let at = RwSignal::new(None::<String>);
    let look = Look::new();
    let meeting = RwSignal::new(Load::<MeetingPage>::Loading);
    let go = RwSignal::new(None::<Place>);
    let user = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });
    let whose = move || user.get_untracked().unwrap_or_default();
    let load = Callback::new(move |()| {
        if user.with_untracked(Option::is_none) {
            return;
        }
        read(
            account,
            state,
            at,
            "calendar",
            whose(),
            whose,
            async |supa, s| match s {
                Some(s) => supa.club_calendar(&s).await,
                None => Err(ErrorCode::A401),
            },
        );
    });
    // Somebody else's calendar isn't shown while theirs is read.
    Effect::new(move |was: Option<Option<String>>| {
        let now = user.get();
        if was.is_some_and(|w| w != now) {
            state.set(Load::Loading);
            meeting.set(Load::Loading);
            look.clear();
        }
        now
    });

    // On PC the first one that has a page stands beside the list until another is chosen, or
    // when the chosen one isn't in it any more.
    Effect::new(move |_| {
        if !pc.get() || club.get() != ClubPage::Calendar {
            return;
        }
        let mine = look.mine.get();
        let first = state.with(|s| match s {
            Load::Ready(p) => {
                let all = || p.items.iter().filter(move |i| !mine || i.mine);
                let there = look.item.with(|x| all().any(|i| Some(&i.id) == x.as_ref()));
                (!there).then(|| {
                    all()
                        .find(|i| i.kind != Kind::Period)
                        .or_else(|| all().next())
                        .map(|i| i.id.clone())
                })
            }
            _ => None,
        });
        if let Some(first) = first
            && look.item.with_untracked(|x| *x != first)
        {
            look.item.set(first);
        }
    });
    // A meeting is read whole for its programme and who was invited.
    let load_meeting = move |id: String| {
        meeting.set(Load::Loading);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.meeting_page(&s, &id).await,
                Err(code) => Err(code),
            };
            if look.item.get_untracked().as_ref() == Some(&id) {
                // The same copy its own page keeps.
                meeting.set(shown_or_kept(
                    got,
                    &format!("wameedh.meeting.{}.{id}", whose()),
                ));
            }
        });
    };
    let chosen_meeting = Memo::new(move |_| {
        let id = look.item.get()?;
        let is = state.with(|s| match s {
            Load::Ready(p) => p
                .items
                .iter()
                .any(|i| i.id == id && i.kind == Kind::Meeting),
            _ => false,
        });
        is.then_some(id)
    });
    Effect::new(move |_| {
        if let Some(id) = chosen_meeting.get() {
            load_meeting(id);
        }
    });

    let acts = CalendarActs {
        back: Callback::new(move |()| club.set(ClubPage::List)),
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load.run(());
        }),
        open: Callback::new(move |i: Item| go.set(place_of(&i))),
        pdf: Callback::new(move |()| {
            let lang: Lang = ui.lang.get_untracked();
            let made: Option<pdf::Table> = state.with_untracked(|s| match s {
                Load::Ready(p) => Some(table(lang, p, look.mine.get_untracked())),
                _ => None,
            });
            if let Some(made) = made {
                leptos::task::spawn_local(async move {
                    save_pdf(lang, made, "cal-count").await;
                });
            }
        }),
        retry_meeting: Callback::new(move |()| {
            if let Some(id) = chosen_meeting.get_untracked() {
                load_meeting(id);
            }
        }),
    };
    Section {
        load,
        look,
        go,
        screen: Callback::new(move |phone| {
            view! {
                <Calendar state=state loaded_at=at look=look meeting=meeting offline=offline acts=acts phone=phone />
            }
            .into_any()
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_one_has_its_page() {
        let of = |kind, mine, gives| {
            place_of(&Item {
                kind,
                mine,
                gives,
                id: "i1".into(),
                slug: Some("kicad".into()),
                project: Some("p1".into()),
                ..Item::default()
            })
            .map(|p| p.path())
        };
        let at = |s: &str| Some(s.to_string());
        assert_eq!(of(Kind::Session, false, false), at("/w/kicad"));
        assert_eq!(
            of(Kind::Session, true, false),
            at("/w/kicad/learn/session/i1")
        );
        // Who gives it doesn't learn in it.
        assert_eq!(of(Kind::Session, true, true), at("/w/kicad"));
        assert_eq!(
            of(Kind::WorkshopTask, true, false),
            at("/w/kicad/learn/task/i1")
        );
        assert_eq!(
            of(Kind::ProjectTask, true, false),
            at("/projects/p1/tasks/i1")
        );
        assert_eq!(of(Kind::Meeting, true, false), at("/meetings/i1"));
        assert_eq!(of(Kind::Task, true, false), at("/tasks/i1"));
        assert_eq!(of(Kind::Period, true, false), None);
    }
}
