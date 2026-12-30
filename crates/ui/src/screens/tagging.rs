//! P5.06 Tag people (phone 170:21898 to 170:22488, PC 453:137399): one field that works like
//! a search, over a picture or in Review. Someone who runs Media sees who is on the picture
//! and can take them off; anyone else only adds. A guest types a name, which the media team
//! checks (P5.09).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::media::{Step, Tagged};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::no_posts::Finder;
use crate::screens::tagged_person::{TaggedSheet, Wishes};

/// One change to who is on a picture.
#[derive(Debug, Clone, PartialEq)]
pub enum Tag {
    Add(FoundPerson),
    /// A guest's own words.
    Name(String),
    Remove(String),
}

/// Saves a change: the picture, the change, and who hears how it went.
pub type TagAnswer = Callback<Result<(), ErrorCode>>;

#[derive(Clone, Copy)]
pub struct Tagging {
    pub save: Callback<(String, Tag, TagAnswer)>,
    pub finder: Finder,
    /// Nobody is signed in: a name is typed, not found.
    pub guest: Signal<bool>,
    /// "Doesn't want to appear in posts", changed from someone on the picture.
    pub wishes: Wishes,
}

/// "Amina Belkacem, Yanis Amrani, Lina Haddad and 3 more".
/// `keep` names are shown; one more than that is written too, as "and 1 more" is as long.
pub fn some_names(lang: Lang, people: &[Tagged], keep: usize) -> String {
    let names: Vec<_> = people.iter().map(|p| p.name.clone()).collect();
    names_line(lang, &names, keep)
}

pub fn names_line(lang: Lang, names: &[String], keep: usize) -> String {
    let comma = t(lang, "rv-comma", None);
    if names.len() <= keep + 1 {
        return names.join(&comma);
    }
    let mut a = FluentArgs::new();
    a.set("names", names[..keep].join(&comma));
    a.set("n", (names.len() - keep) as u32);
    t(lang, "tg-more", Some(&a))
}

/// One line for each person on the picture who doesn't want to appear in posts; whoever may
/// change it opens that person from it.
#[component]
pub(crate) fn NoPostsNotes(
    #[prop(into)] people: Signal<Vec<Tagged>>,
    /// The picture.
    #[prop(into)]
    item: Signal<Option<String>>,
    tagging: Tagging,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let one = RwSignal::new(None::<Tagged>);
    let lines = move || {
        people
            .get()
            .into_iter()
            .filter(|p| p.no_posts)
            .map(|p| {
                let mut a = FluentArgs::new();
                a.set("name", p.name.clone());
                let words = t(ui.lang.get(), "tg-no-posts", Some(&a));
                if tagging.wishes.may.get() {
                    view! {
                        <button type="button" class="t-label-regular tg-note tg-note-open" on:click=move |_| one.set(Some(p.clone()))>
                            <IconView icon=Icon::Alert size=18 /><span>{words}</span><IconView icon=Icon::Chevron size=20 />
                        </button>
                    }
                    .into_any()
                } else {
                    view! {
                        <p class="t-label-regular tg-note"><IconView icon=Icon::Alert size=18 /><span>{words}</span></p>
                    }
                    .into_any()
                }
            })
            .collect_view()
    };
    view! {
        {lines}
        <TaggedSheet person=one item=item tagging=tagging />
    }
}

/// The side of a PC page: "On the picture", the names, the note and Tag people.
#[component]
pub(crate) fn OnPicture(
    #[prop(into)] people: Signal<Vec<Tagged>>,
    /// The picture.
    #[prop(into)]
    item: Signal<Option<String>>,
    tagging: Tagging,
    on_tag: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let names = move || {
        let comma = t(ui.lang.get(), "rv-comma", None);
        people.with(|p| {
            p.iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join(&comma)
        })
    };
    view! {
        <section class="tg-on">
            <Show when=move || !people.with(Vec::is_empty)>
                <h2 class="t-label">{tr("tg-on")}</h2>
                <p class="t-body">{names}</p>
                <NoPostsNotes people=people item=item tagging=tagging />
            </Show>
            <Button label=tr("tg-title") kind=ButtonKind::Quiet on_click=on_tag />
        </section>
    }
}

/// The people a search found, to choose one.
#[component]
pub(crate) fn FoundPeople(
    #[prop(into)] found: Signal<Vec<FoundPerson>>,
    on_pick: Callback<FoundPerson>,
) -> impl IntoView {
    let one = move |p: FoundPerson| {
        let p2 = p.clone();
        view! {
            <button type="button" class="np-found" on:click=move |_| on_pick.run(p2.clone())>
                <span class="t-body-strong">{p.name}</span>
                {p.username.map(|u| view! { <span class="t-caption np-found-user">{format!("\u{2066}@{u}\u{2069}")}</span> })}
            </button>
        }
    };
    move || {
        let found = found.get();
        (!found.is_empty()).then(
            || view! { <div class="np-results">{found.into_iter().map(one).collect_view()}</div> },
        )
    }
}

/// The search field and what it finds.
#[component]
pub(crate) fn PersonSearch(
    finder: Finder,
    #[prop(into)] label: Signal<String>,
    /// Under the field while nothing is found.
    #[prop(into)]
    help: Signal<String>,
    /// A guest types freely: nothing is looked for.
    #[prop(into)]
    free: Signal<bool>,
    on_pick: Callback<FoundPerson>,
    on_enter: Callback<()>,
    /// The sheet it is on: typing starts as soon as it opens.
    open: RwSignal<bool>,
) -> impl IntoView {
    let input = NodeRef::<leptos::html::Input>::new();
    Effect::new(move |_| {
        if open.get()
            && let Some(i) = input.get()
        {
            request_animation_frame(move || {
                let _ = i.focus();
            });
        }
    });
    let ui = expect_context::<Ui>();
    let none = move || !free.get() && finder.none.get();
    view! {
        <div class="np-find">
            <label class="field">
                <span class="field-label t-label">{label}</span>
                <div class="field-box search">
                    <IconView icon=Icon::At size=20 />
                    <input node_ref=input class="field-input t-body" type="text" autocomplete="off" maxlength="80"
                        prop:value=move || finder.words.get()
                        on:input=move |ev| finder.words.set(event_target_value(&ev))
                        on:keydown=move |ev| if ev.key() == "Enter" && !ev.is_composing() {
                            ev.prevent_default();
                            on_enter.run(());
                        } />
                </div>
            </label>
            {move || none().then(|| view! {
                <div class="np-results" role="status"><p class="t-body-strong tg-none">{t(ui.lang.get(), "tg-none", None)}</p></div>
            })}
            {move || {
                let found = finder.found.get();
                if found.is_empty() || free.get() {
                    return view! { <p class="t-caption np-help">{help}</p> }.into_any();
                }
                view! { <FoundPeople found=found on_pick=on_pick /> }.into_any()
            }}
        </div>
    }
}

/// People picked one by one: the search, then each of them with a way to take them off.
#[component]
pub(crate) fn PeopleField(
    finder: Finder,
    people: RwSignal<Vec<Step>>,
    /// The sheet it is on, when typing starts here as soon as it opens.
    #[prop(optional)]
    focus: Option<RwSignal<bool>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let pick = Callback::new(move |p: FoundPerson| {
        people.update(|l| {
            if !l.iter().any(|x| x.id == p.id) {
                l.push(Step {
                    id: p.id,
                    name: p.name,
                });
            }
        });
        finder.words.set(String::new());
        finder.found.set(Vec::new());
    });
    let first = Callback::new(move |_: ()| {
        if let Some(p) = finder.found.get_untracked().into_iter().next() {
            pick.run(p);
        }
    });
    let picked = move || {
        let list = people.get();
        (!list.is_empty()).then(|| {
            let rows = list.into_iter().map(|p| {
                let mut a = FluentArgs::new();
                a.set("name", p.name.clone());
                view! {
                    <div class="tg-row">
                        <span class="t-body">{p.name}</span>
                        <button type="button" class="tg-off" aria-label=t(ui.lang.get(), "mf-without", Some(&a))
                            on:click=move |_| people.update(|l| l.retain(|x| x.id != p.id))>
                            <IconView icon=Icon::Close size=19 />
                        </button>
                    </div>
                }
            }).collect_view();
            view! { <div class="fd-people">{rows}</div> }
        })
    };
    view! {
        <PersonSearch finder=finder label=tr("fd-people") help=tr("np-find-help") free=false
            on_pick=pick on_enter=first open=focus.unwrap_or_else(|| RwSignal::new(false)) />
        {picked}
    }
}

#[derive(Debug, Clone, PartialEq)]
enum After {
    Added(String),
    /// A guest's name, waiting for the media team.
    Waits,
    Failed(String),
}

#[component]
pub fn TagSheet(
    open: RwSignal<bool>,
    /// The picture.
    #[prop(into)]
    item: Signal<Option<String>>,
    #[prop(into)] people: Signal<Vec<Tagged>>,
    /// May see who is on it.
    #[prop(into)]
    runs: Signal<bool>,
    /// May take someone off.
    #[prop(into)]
    edits: Signal<bool>,
    tagging: Tagging,
    /// Debug pages: "added", "waits".
    #[prop(optional_no_strip)]
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let finder = tagging.finder;
    let guest = tagging.guest;
    let after = RwSignal::new(match start {
        Some("added") => Some(After::Added("Amina Belkacem".into())),
        Some("waits") => Some(After::Waits),
        _ => None,
    });
    let busy = RwSignal::new(false);
    // Someone chosen in the list: their own sheet takes this one's place.
    let one = RwSignal::new(None::<Tagged>);
    // Opened again, or on another picture, it starts clean.
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now {
            finder.words.set(String::new());
            after.set(None);
        }
        now
    });
    let save = move |tag: Tag| {
        let Some(id) = item.get_untracked().filter(|_| !busy.get_untracked()) else {
            return;
        };
        busy.set(true);
        after.set(None);
        let then = match &tag {
            Tag::Add(p) => Some(After::Added(p.name.clone())),
            Tag::Name(_) => Some(After::Waits),
            Tag::Remove(_) => None,
        };
        tagging.save.run((
            id,
            tag,
            Callback::new(move |got: Result<(), ErrorCode>| {
                if busy.try_set(false).is_some() {
                    return;
                }
                after.set(match got {
                    Ok(()) => {
                        if then.is_some() {
                            finder.words.set(String::new());
                            finder.found.set(Vec::new());
                        }
                        then.clone()
                    }
                    Err(code) => Some(After::Failed(code.as_str().into())),
                });
            }),
        ));
    };
    let shows = Signal::derive(move || runs.get() && !people.with(Vec::is_empty));
    let title = Signal::derive(move || {
        t(
            ui.lang.get(),
            if shows.get() { "tg-people" } else { "tg-title" },
            None,
        )
    });
    let typed = move || finder.words.with(|w| w.trim().chars().count() >= 2);
    let add_name = Callback::new(move |_: ()| {
        if guest.get_untracked() && typed() {
            save(Tag::Name(finder.words.get_untracked().trim().to_string()));
        }
    });
    let note = move || {
        let lang = ui.lang.get();
        after.get().map(|n| {
            let mut a = FluentArgs::new();
            let (class, icon, key) = match n {
                After::Added(name) => {
                    a.set("name", name);
                    ("form-message-success", Icon::Check, "tg-added")
                }
                After::Waits => ("form-message-success", Icon::Check, "tg-waits"),
                After::Failed(code) => {
                    a.set("code", code);
                    ("form-message-error", Icon::Alert, "tg-failed")
                }
            };
            view! {
                <p class=format!("form-message t-label-regular tg-after {class}") role="status">
                    <IconView icon=icon size=18 /><span>{t(lang, key, Some(&a))}</span>
                </p>
            }
        })
    };
    let done = move || matches!(after.get(), Some(After::Added(_) | After::Waits));
    let waits = move || after.with(|a| *a == Some(After::Waits));
    let help = Signal::derive(move || {
        let guest = guest.get() && typed();
        t(
            ui.lang.get(),
            if guest {
                "tg-guest-help"
            } else {
                "np-find-help"
            },
            None,
        )
    });
    view! {
        <Sheet open=open title=title form=true tall=true
            actions=Box::new(move || view! {
                {move || (guest.get() && typed() && !waits()).then(|| view! { <Button label=tr("tg-add") busy=busy on_click=add_name /> })}
                {move || (done() && !typed()).then(|| view! {
                    <Button label=tr("tg-done") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                })}
            }.into_any())>
            <div class="tg">
                {note}
                <Show when=move || shows.get()>
                    <div class="tg-list">
                        {move || people.get().into_iter().map(|p| {
                            let id = p.id.clone();
                            let mut a = FluentArgs::new();
                            a.set("name", p.name.clone());
                            let off = t(ui.lang.get(), "tg-remove", Some(&a));
                            view! {
                                <div class="tg-person">
                                    <div class="tg-row">
                                        {if edits.get() && tagging.wishes.may.get() {
                                            let who = p.clone();
                                            view! {
                                                <button type="button" class="t-body tg-who"
                                                    on:click=move |_| { open.set(false); one.set(Some(who.clone())) }>{p.name.clone()}</button>
                                            }.into_any()
                                        } else {
                                            view! { <span class="t-body">{p.name.clone()}</span> }.into_any()
                                        }}
                                        {edits.get().then(|| view! {
                                            <button type="button" class="tg-off" aria-label=off on:click=move |_| save(Tag::Remove(id.clone()))>
                                                <IconView icon=Icon::Close size=19 />
                                            </button>
                                        })}
                                    </div>
                                    {p.no_posts.then(|| view! {
                                        <span class="t-caption tg-note"><IconView icon=Icon::Alert size=17 /><span>{t(ui.lang.get(), "np-switch", None)}</span></span>
                                    })}
                                </div>
                            }
                        }).collect_view()}
                    </div>
                </Show>
                <Show when=move || !waits()>
                    <PersonSearch finder=finder label=tr("tg-field") help=help free=guest open=open
                        on_pick=Callback::new(move |p| save(Tag::Add(p))) on_enter=add_name />
                </Show>
            </div>
        </Sheet>
        <TaggedSheet person=one item=item tagging=tagging />
    }
}

/// Figma's six, the first of whom doesn't want to appear in posts.
#[cfg(debug_assertions)]
pub(crate) fn debug_people() -> Vec<Tagged> {
    [
        "Amina Belkacem",
        "Yanis Amrani",
        "Lina Haddad",
        "Omar Bensaid",
        "Meriem Kaci",
        "Anis Ferhat",
    ]
    .into_iter()
    .enumerate()
    .map(|(n, name)| Tagged {
        id: n.to_string(),
        name: name.into(),
        no_posts: n == 0,
    })
    .collect()
}

/// The first of the six, as in the list behind Media's ⋯.
#[cfg(debug_assertions)]
fn debug_wishes() -> Wishes {
    use crate::screens::no_posts::{NoPostsChange, NoPostsState};
    use wameedh_supa::people::NoPosts;
    Wishes {
        may: Signal::stored(true),
        list: RwSignal::new(NoPostsState::Ready(vec![NoPosts {
            id: "0".into(),
            name: "Amina Belkacem".into(),
            username: None,
            reason: Some("Told the media team during session 2 of Embedded Systems".into()),
            set_by: Some("Rania Saidi".into()),
            since: Some("2026-12-08".into()),
        }])),
        load: Callback::new(|_| ()),
        save: Callback::new(|(_, _, done): (String, NoPostsChange, TagAnswer)| done.run(Ok(()))),
    }
}

#[cfg(debug_assertions)]
pub(crate) fn debug_tagging(state: &str) -> Tagging {
    let finder = Finder::new();
    let one = |name: &str, user: &str| FoundPerson {
        id: user.into(),
        name: name.into(),
        username: Some(user.into()),
        ..Default::default()
    };
    match state {
        "short" => finder.words.set("am".into()),
        "found" => {
            finder.words.set("amin".into());
            finder.found.set(vec![
                one("Amina Belkacem", "amina.bk"),
                one("Amine Kaci", "amine.k"),
            ]);
        }
        "nobody" => {
            finder.words.set("0661 99".into());
            finder.none.set(true);
        }
        "guest" => finder.words.set("Mehdi from the robotics team".into()),
        _ => {}
    }
    Tagging {
        save: Callback::new(|(_, _, done): (String, Tag, TagAnswer)| done.run(Ok(()))),
        finder,
        guest: Signal::stored(state == "guest"),
        wishes: debug_wishes(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_names_are_cut_at_three() {
        let p = debug_people();
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(
            plain(some_names(Lang::En, &p, 3)),
            "Amina Belkacem, Yanis Amrani, Lina Haddad and 3 more"
        );
        assert_eq!(
            plain(some_names(Lang::En, &p[..4], 3)),
            "Amina Belkacem, Yanis Amrani, Lina Haddad, Omar Bensaid"
        );
    }
}
