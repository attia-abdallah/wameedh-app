//! "Who can see it" of a picture, in Upload, Review and on the picture: its five answers, and
//! the sheet that picks people by name (983:62279, PC 983:62483, Arabic 983:62371).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::media::Step;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;
use crate::screens::no_posts::Finder;
use crate::screens::tagging::{PeopleField, names_line};

/// The answer that opens the sheet.
pub const PEOPLE: &str = "people";

/// The answers to "Who can see it".
pub(crate) fn who_sees(lang: Lang, of_workshop: bool) -> Vec<(String, String)> {
    let album = if of_workshop {
        "mu-see-workshop"
    } else {
        "mu-see-album"
    };
    [
        ("album", album),
        ("board", "mu-see-board"),
        ("media", "mu-see-media"),
        ("admin", "mu-see-admin"),
        (PEOPLE, "mu-see-people"),
    ]
    .into_iter()
    .map(|(v, k)| (v.to_string(), t(lang, k, None)))
    .collect()
}

/// The names in the box, once people are picked.
pub(crate) fn seen_names(lang: Lang, value: &str, people: &[Step]) -> Option<String> {
    let names: Vec<_> = people.iter().map(|p| p.name.clone()).collect();
    (value == PEOPLE && !names.is_empty()).then(|| names_line(lang, &names, 2))
}

/// The sheet of specific people. Nothing changes until Save.
#[derive(Clone, Copy)]
pub struct SeenBy {
    pub open: RwSignal<bool>,
    people: RwSignal<Vec<Step>>,
    pub finder: Finder,
}

impl SeenBy {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            people: RwSignal::new(Vec::new()),
            finder: Finder::new(),
        }
    }

    pub fn show(self, people: Vec<Step>) {
        self.people.set(people);
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.open.set(true);
    }
}

impl Default for SeenBy {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub(crate) fn SeenBySheet(
    seen: SeenBy,
    #[prop(into)] title: Signal<String>,
    on_save: Callback<Vec<Step>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let open = seen.open;
    let nobody = Signal::derive(move || seen.people.with(Vec::is_empty));
    let save = Callback::new(move |_| {
        on_save.run(seen.people.get_untracked());
        open.set(false);
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("np-save") disabled=nobody on_click=save />
            }.into_any())>
            <PeopleField finder=seen.finder people=seen.people focus=open />
        </Sheet>
    }
}
