//! Somebody's profile opened from their name, over the page it was pressed on (abdallah,
//! 29 Dec). The page stays as it was underneath: its list, its filter, its place in it. Back
//! only takes the profile away.

use super::{Nav, club, people, person};
use crate::shared::leaving::Leaving;
use crate::shared::names::{OpensPerson, OverPage};
use leptos::prelude::*;

/// What stands over the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Over {
    #[default]
    Nothing,
    /// The Person page (P0.31), for who reads people's pages.
    Person,
    /// The public profile (P0.45), for everybody else.
    Public,
}

pub fn start(nav: Nav, people: people::Section, club: club::Section, person: person::Section) {
    let over = people.over;
    let open = RwSignal::new(false);
    // Whose page was open before: a name pressed on somebody's page comes back to them.
    let before = StoredValue::new(None::<String>);
    let leaving = Leaving::new(open, Signal::stored(false), Signal::stored(false));
    let reads_people = move || {
        nav.account.powers.with_untracked(|p| {
            let p = p.get("people");
            p.view || p.edit
        })
    };
    let person_open = Callback::new(move |(id, name): (String, String)| {
        let to = if reads_people() {
            Over::Person
        } else {
            Over::Public
        };
        if over.get_untracked() == Over::Nothing {
            before.set_value(match to {
                Over::Person => people.person_open.get_untracked(),
                _ => club.profile_open.get_untracked(),
            });
        }
        over.set(to);
        if to == Over::Person {
            people.pressed_name.set(name);
            people.open_person.run(id);
        } else {
            club.open_public.run(id);
        }
        open.set(true);
    });
    Effect::new(move |_| {
        if open.get() {
            return;
        }
        let was = over.get_untracked();
        if was == Over::Nothing {
            return;
        }
        let back = before.try_update_value(Option::take).flatten();
        people.giving.set(None);
        person.notify_to.set(None);
        match (was, back) {
            (Over::Person, Some(id)) => people.open_person.run(id),
            (Over::Person, None) => people.person_open.set(None),
            (_, Some(id)) => club.open_public.run(id),
            (_, None) => club.profile_open.set(None),
        }
        over.set(Over::Nothing);
    });
    // Another section, tab or page chosen: it leaves with the page it was over.
    Effect::new(move |was: Option<()>| {
        nav.pc_section.track();
        nav.tab.track();
        nav.phone_tool.track();
        nav.route.track();
        if was.is_some() {
            before.set_value(None);
            open.set(false);
        }
    });
    // The page's own Back closes what it opened by emptying it.
    Effect::new(move |_| {
        let gone = match over.get() {
            Over::Nothing => false,
            Over::Person => people.person_open.with(Option::is_none),
            Over::Public => club.profile_open.with(Option::is_none),
        };
        if gone {
            leaving.close().run(());
        }
    });
    provide_context(OpensPerson(person_open));
    provide_context(OverPage {
        open: open.into(),
        screen: Callback::new(move |phone| {
            view! {
                {move || match over.get() {
                    Over::Nothing => None,
                    Over::Person if people.giving.with(Option::is_some) => Some(people.give_screen.run(phone)),
                    Over::Person if person.notify_to.with(Option::is_some) && !person.notify_dialog.get() => {
                        Some(person.notify_screen.run(phone))
                    }
                    Over::Person => Some(person.person_screen.run(phone)),
                    Over::Public => Some(club.profile_screen.run(phone)),
                }}
            }
            .into_any()
        }),
    });
}
