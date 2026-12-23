//! The people searches: each answers what was typed, a moment after the last key.

use leptos::prelude::*;

use crate::screens::no_posts::Finder;
use crate::session::Account;

/// `finder` finds people while `allowed`, from three letters on.
pub fn answer(account: Account, finder: Finder, allowed: impl Fn() -> bool + 'static) {
    Effect::new(move |_| {
        let words = finder.words.get();
        finder.none.set(false);
        if !allowed() || words.trim().chars().count() < 3 {
            finder.found.set(Vec::new());
            return;
        }
        set_timeout(
            move || {
                if finder.words.get_untracked() != words {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let (Some(supa), Some(s)) =
                        (crate::session::supa(), account.session.get_untracked())
                    else {
                        return;
                    };
                    if let Ok(found) = supa.find_people(&s, &words).await
                        && finder.words.get_untracked() == words
                    {
                        finder.none.set(found.is_empty());
                        finder.found.set(found);
                    }
                });
            },
            std::time::Duration::from_millis(250),
        );
    });
}
