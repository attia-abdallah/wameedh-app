//! The pages Ctrl K offers.

use super::club;
use super::people;
use super::powers;
use super::questions;
use super::settings;
use super::workshops;
use super::years;
use super::{Nav, Sections};
use crate::screens::club::ClubPage;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub palette_pages: Signal<Vec<crate::controls::PaletteItem>>,
}

pub fn start(nav: Nav, all: Sections) -> Section {
    let Nav {
        account,
        pc_section,
        route,
        ui,
        ..
    } = nav;
    let workshops::Section { open_search, .. } = all.workshops;
    let people::Section {
        giving,
        person_open,
        ..
    } = all.people;
    let club::Section { profile_open, .. } = all.club;
    let club_home = all.club_home;
    let to_club = move |p: ClubPage| {
        pc_section.set("club");
        profile_open.set(None);
        club_home.open.run(p);
    };
    let settings::Section { open_fonts, .. } = all.settings;
    let powers::Section {
        grant_open,
        open_grant,
        open_powers,
        open_titles,
        powers_open,
        titles_open,
        ..
    } = all.powers;
    let years::Section {
        hands_over,
        open_handover,
        open_past,
        ..
    } = all.years;
    let questions::Section { open_pq, .. } = all.questions;
    let palette_pages = Signal::derive(move || {
        let mut pages = vec![
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Search,
                title: crate::i18n::t(ui.lang.get(), "search-workshops", None),
                meta: None,
                run: open_search,
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "news-title", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::News)),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "boards-title", None),
                meta: None,
                run: Callback::new(move |_| {
                    to_club(ClubPage::Boards);
                }),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "ach-title", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::Achievements)),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "mwk-title", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::MemberWorks)),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "clb-about", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::About)),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "clb-guide", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::Guide(None))),
            },
            crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "alumni-name", None),
                meta: None,
                run: Callback::new(move |_| route.set(super::Route::Alumni)),
            },
        ];
        if account.signed_in() {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "cal-title", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::Calendar)),
            });
        }
        if all.members.seen.get() {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "mbr-title", None),
                meta: None,
                run: Callback::new(move |_| to_club(ClubPage::Members)),
            });
        }
        // Only when the list has something for them.
        if all.logistics.components.seen.get() {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Club,
                title: crate::i18n::t(ui.lang.get(), "cp-title", None),
                meta: None,
                run: Callback::new(move |_| {
                    to_club(ClubPage::List);
                    all.logistics.components.open.set(Some(false));
                }),
            });
        }
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "grant-title", None),
                meta: None,
                run: open_grant,
            });
        }
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "titles-title", None),
                meta: None,
                run: open_titles,
            });
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "past-title", None),
                meta: None,
                run: open_past,
            });
        }
        if hands_over.get() {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "handover-menu", None),
                meta: None,
                run: open_handover,
            });
        }
        if account.powers.with(|p| p.app_admin) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Manage,
                title: crate::i18n::t(ui.lang.get(), "pq-title", None),
                meta: None,
                run: open_pq,
            });
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Manage,
                title: crate::i18n::t(ui.lang.get(), "fonts-title", None),
                meta: None,
                run: open_fonts,
            });
        }
        if account.powers.with(|p| p.sees("audit_log")) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::People,
                title: crate::i18n::t(ui.lang.get(), "audit-title", None),
                meta: None,
                run: Callback::new(move |_| {
                    giving.set(None);
                    person_open.set(None);
                    powers_open.set(false);
                    titles_open.set(false);
                    grant_open.set(false);
                    // The Audit log is its own tool in the Manage group (screen map).
                    pc_section.set("audit");
                }),
            });
        }
        if account.powers.with(|p| p.get("inventory").edit) {
            pages.push(crate::controls::PaletteItem {
                icon: crate::icons::Icon::Manage,
                title: crate::i18n::t(ui.lang.get(), "ln-lend-something", None),
                meta: None,
                run: Callback::new(move |_| {
                    pc_section.set("logistics");
                    all.logistics.lend.run(());
                }),
            });
        }
        if !account.powers.with(|p| p.sees("titles")) {
            return pages;
        }
        pages.push(crate::controls::PaletteItem {
            icon: crate::icons::Icon::People,
            title: crate::i18n::t(ui.lang.get(), "powers-title", None),
            meta: None,
            run: open_powers,
        });
        pages
    });
    Section { palette_pages }
}
