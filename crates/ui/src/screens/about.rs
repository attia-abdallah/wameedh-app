//! P6.02 About Wameedh (Figma 186:35534; PC 186:35977): the bulb, which is the light switch,
//! the club's words and pictures, this year's board and how to write to the club.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::club::{About as AboutPage, Seat};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, Lockup, RichRead, RowEnd, SkeletonRow,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::prefs::{self, Theme};
use crate::screens::club_text::{ClubPicture, words};
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::media::Thumbs;
use crate::screens::people::title_name;
use crate::shared::load::Load;

pub const EMAIL: &str = "wameedh.sc@gmail.com";

#[derive(Clone, Copy)]
pub struct AboutActs {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub edit: Callback<()>,
    /// Somebody of the board; none for a visitor.
    pub person: Signal<Option<Callback<(String, String)>>>,
    pub boards: Callback<()>,
}

fn seat_title(lang: Lang, s: &Seat) -> String {
    let own = match lang {
        Lang::Fr => s.fr.clone(),
        Lang::Ar => s.ar.clone(),
        Lang::En => None,
    };
    own.unwrap_or_else(|| title_name(lang, s.builtin.as_deref(), &s.title))
}

/// The club's bulb: pressed, it goes dark, flashes, and the app changes between Night and
/// Frostlight (186:35609, 186:35683).
#[component]
pub fn Bulb(
    /// "down" or "flash", on the debug pages.
    #[prop(optional_no_strip)]
    held: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let flash = RwSignal::new(held == Some("flash"));
    let press = move |_| {
        if flash.get_untracked() {
            return;
        }
        flash.set(true);
        let then = |ms: u64, what: Box<dyn Fn()>| {
            set_timeout(what, std::time::Duration::from_millis(ms));
        };
        then(
            90,
            Box::new(move || {
                let to = match ui.theme.get_untracked() {
                    Theme::Night => Theme::Frostlight,
                    Theme::Frostlight => Theme::Night,
                };
                ui.theme.set(to);
                prefs::store_theme(to);
            }),
        );
        then(
            1000,
            Box::new(move || {
                let _ = flash.try_set(false);
            }),
        );
    };
    let label = move || {
        let k = match ui.theme.get() {
            Theme::Night => "clb-light-on",
            Theme::Frostlight => "clb-light-off",
        };
        t(ui.lang.get(), k, None)
    };
    view! {
        <button type="button" class="ab-bulb reveal-mark" class:flash=move || flash.get() class:ab-down=held == Some("down")
            aria-label=label on:click=press>
            <span class="mark-base"></span>
            <span class="mark-lit"></span>
            <span class="spark"></span>
        </button>
    }
}

#[component]
pub fn About(
    #[prop(into)] state: Signal<Load<AboutPage>>,
    thumbs: Thumbs,
    acts: AboutActs,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    #[prop(optional_no_strip)] held: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let edits = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.edits)));
    let edit = move || {
        edits.get().then(
            || view! { <Button label=tr("clb-edit") kind=ButtonKind::Quiet on_click=acts.edit /> },
        )
    };
    let top = move || {
        view! {
            <div class="ab-top">
                <Bulb held=held />
                <Lockup />
                {(!phone).then(|| view! { <span class="ab-edit">{edit}</span> })}
            </div>
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        let a = match state.get() {
            Load::Loading => {
                return view! {
                    <div class="ab-waits" role="status" aria-label=tr("clb-loading")>
                        <span class="sk ab-line"></span><span class="sk ab-line"></span><span class="sk ab-line ab-short"></span>
                        <div class="ab-wall">{(0..3).map(|_| view! { <span class="sk ab-picture"></span> }).collect_view()}</div>
                        {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                    </div>
                }
                .into_any();
            }
            Load::Error(code) => return not_loaded(lang, "clb-not-loaded", code, acts.retry),
            Load::Ready(a) => a,
        };
        let old = move || {
            let at = loaded_at.get();
            (offline.get() || at.is_some()).then(|| offline_line(ui.lang.get(), at))
        };
        let wall = (!a.pictures.is_empty()).then(|| {
            view! {
                <div class="ab-wall">
                    {a.pictures.iter().take(if phone { 12 } else { 6 }).map(|id| view! { <ClubPicture id=id.clone() thumbs=thumbs /> }).collect_view()}
                </div>
            }
        });
        let mut years = fluent_bundle::FluentArgs::new();
        years.set("from", a.year.to_string());
        years.set("to", (a.year + 1).to_string());
        let seats = a
            .board
            .iter()
            .map(|s| {
                let (title, who) = (seat_title(lang, s), (s.id.clone(), s.name.clone()));
                let name = s.name.clone();
                view! {
                    {move || {
                        let end = RowEnd::Value(Signal::stored(title.clone()));
                        let who = who.clone();
                        match acts.person.get() {
                            Some(open) => view! {
                                <ListRow title=name.clone() end=end on_click=Callback::new(move |()| open.run(who.clone())) />
                            }.into_any(),
                            None => view! {
                                <div class="row">
                                    <span class="row-text"><span class="row-title t-body">{name.clone()}</span></span>
                                    <span class="row-value t-body">{title.clone()}</span>
                                </div>
                            }.into_any(),
                        }
                    }}
                }
            })
            .collect_view();
        let board = (!a.board.is_empty()).then(|| {
            view! {
                <h2 class="t-headline ab-head">{t(lang, "clb-board", Some(&years))}</h2>
                <ListCard>{seats}</ListCard>
            }
        });
        let past = move || {
            acts.person.with(Option::is_some).then(|| view! {
                <ListCard><ListRow title=tr("boards-title") end=RowEnd::Chevron on_click=acts.boards /></ListCard>
            })
        };
        view! {
            {old}
            <div class="ab-two">
                <div class="ab-left">
                    {(!phone).then(top)}
                    <RichRead blocks=words(lang, Some(&a.text), "about").body files=None />
                    {wall}
                </div>
                <div class="ab-right">
                    {board}
                    {past}
                    <h2 class="t-headline ab-head">{t(lang, "clb-contact", None)}</h2>
                    <ListCard>
                        <a class="row row-button" href=format!("mailto:{EMAIL}")>
                            <span class="row-text"><span class="row-title t-body">{t(lang, "clb-email", None)}</span></span>
                            <span class="row-value t-body"><bdi>{EMAIL}</bdi></span>
                        </a>
                    </ListCard>
                </div>
            </div>
        }
        .into_any()
    };
    // While it loads, or when it didn't, the bulb still stands over what shows.
    let waits = Memo::new(move |_| state.with(|s| !matches!(s, Load::Ready(_))));
    view! {
        <div class="pj-page ab" class:cb-pane=!phone aria-label=tr("clb-about") role="region">
            {phone.then(|| view! {
                <nav class="cb-nav cb-nav-phone">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| acts.back.run(())) />
                    {edit}
                </nav>
                {top()}
            })}
            {move || (!phone && waits.get()).then(top)}
            {body}
        </div>
    }
}
