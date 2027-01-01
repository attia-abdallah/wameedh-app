//! P6.01 Club (Figma 186:34158; PC 186:34655): the tab's own list, and on PC the page it opens
//! beside it, 400 to its left. What isn't built yet, or isn't for the person, has no row.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{ListCard, ListRow, RowEnd};
use crate::i18n::t;
use crate::screens::achievement::said;
use crate::screens::achievements::{Shown, face};
use crate::screens::media::Thumbs;
use crate::screens::shell::InboxBell;
use wameedh_supa::achievements::Row;

/// What Club shows over its list (phone) or beside it (PC). Components has its own section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClubPage {
    #[default]
    List,
    Boards,
    About,
    /// The results, or the one that is open: the achievements' section has it.
    Achievements,
    /// P6.22, P6.23 and P6.24: on PC they take the whole page.
    Members,
    News,
    Calendar,
    /// Our members' projects, or the one that is open: the same section.
    MemberWorks,
    /// The first-year guide, or one of its parts.
    Guide(Option<&'static str>),
}

#[derive(Clone, Copy)]
pub struct ClubRows {
    pub signed_in: Signal<bool>,
    /// There is a meeting to see, or to call.
    pub meetings: Signal<bool>,
    /// The list of members is for them.
    pub members: Signal<bool>,
    /// The list of components has something for them.
    pub components: Signal<bool>,
    /// It is the page beside the list.
    pub components_open: Signal<bool>,
    /// The latest result everyone sees, how many there are, and its picture.
    pub latest: Signal<Option<Row>>,
    pub results: Signal<usize>,
    /// How many members' projects.
    pub works: Signal<usize>,
    pub cover: Thumbs,
}

#[derive(Clone, Copy)]
pub struct ClubActs {
    pub open: Callback<ClubPage>,
    pub meetings: Callback<()>,
    pub components: Callback<()>,
    pub alumni: Callback<()>,
    pub inbox: Callback<()>,
}

#[component]
pub fn Club(
    #[prop(into)] page: Signal<ClubPage>,
    rows: ClubRows,
    acts: ClubActs,
    phone: bool,
    #[prop(into)] inbox: Signal<u32>,
    /// On PC, what shows beside the list.
    beside: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let on = move |is: fn(ClubPage) -> bool| {
        Signal::derive(move || !phone && !rows.components_open.get() && is(page.get()))
    };
    let to = move |p: ClubPage| Callback::new(move |()| acts.open.run(p));
    let results = move || {
        let n = rows.results.get();
        let (title, on) = (
            tr("ach-title"),
            on(|p| matches!(p, ClubPage::Achievements | ClubPage::List)),
        );
        let go = to(ClubPage::Achievements);
        match n {
            0 => view! { <ListRow title=title selected=on end=RowEnd::Chevron on_click=go /> }.into_any(),
            n => view! { <ListRow title=title caption=n.to_string() selected=on end=RowEnd::Chevron on_click=go /> }.into_any(),
        }
    };
    let works = move || {
        let (title, on) = (tr("mwk-title"), on(|p| p == ClubPage::MemberWorks));
        let go = to(ClubPage::MemberWorks);
        match rows.works.get() {
            0 => view! { <ListRow title=title selected=on end=RowEnd::Chevron on_click=go /> }.into_any(),
            n => view! { <ListRow title=title caption=n.to_string() selected=on end=RowEnd::Chevron on_click=go /> }.into_any(),
        }
    };
    // The latest result stands over the list (186:34159, 186:34655).
    let latest = move || {
        rows.latest.get().map(|r| {
            let words = said(ui.lang.get(), &r.event, r.result.as_deref());
            view! {
                <button type="button" class="cb-latest" on:click=move |_| acts.open.run(ClubPage::Achievements)>
                    {face(&r).map(|key| view! { <span class="cb-latest-cover"><Shown key=key of=rows.cover /></span> })}
                    <span class="t-caption">{tr("ach-latest")}</span>
                    <span class="t-headline" dir="auto">{words}</span>
                </button>
            }
        })
    };
    let list = move || {
        view! {
            <ListCard>
                <ListRow title=tr("news-title") selected=on(|p| p == ClubPage::News) end=RowEnd::Chevron on_click=to(ClubPage::News) />
                {move || rows.signed_in.get().then(|| view! {
                    <ListRow title=tr("cal-title") selected=on(|p| p == ClubPage::Calendar) end=RowEnd::Chevron on_click=to(ClubPage::Calendar) />
                })}
                {move || rows.members.get().then(|| view! {
                    <ListRow title=tr("mbr-title") selected=on(|p| p == ClubPage::Members) end=RowEnd::Chevron on_click=to(ClubPage::Members) />
                })}
                {move || rows.signed_in.get().then(|| view! {
                    <ListRow title=tr("boards-title") selected=on(|p| p == ClubPage::Boards) end=RowEnd::Chevron on_click=to(ClubPage::Boards) />
                })}
                {move || rows.meetings.get().then(|| view! {
                    <ListRow title=tr("mee-meetings") end=RowEnd::Chevron on_click=acts.meetings />
                })}
                {move || rows.components.get().then(|| view! {
                    <ListRow title=tr("cp-title") selected=Signal::derive(move || !phone && rows.components_open.get())
                        end=RowEnd::Chevron on_click=acts.components />
                })}
                {results}
                {works}
                <ListRow title=tr("alumni-name") end=RowEnd::Chevron on_click=acts.alumni />
                <ListRow title=tr("clb-about") selected=on(|p| p == ClubPage::About) end=RowEnd::Chevron on_click=to(ClubPage::About) />
                <ListRow title=tr("clb-guide") selected=on(|p| matches!(p, ClubPage::Guide(_))) end=RowEnd::Chevron on_click=to(ClubPage::Guide(None)) />
            </ListCard>
        }
    };
    if phone {
        return view! {
            <div class="pj pj-phone">
                <header class="pj-top">
                    <h1 class="t-large-title">{tr("tab-club")}</h1>
                    {move || rows.signed_in.get().then(|| view! { <InboxBell count=inbox on_click=acts.inbox /> })}
                </header>
                {latest}
                {list()}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="pj pc-main pj-pc">
            <section class="pj-hub" aria-label=tr("tab-club")>
                <h2 class="t-title">{tr("tab-club")}</h2>
                {latest}
                {list()}
            </section>
            <section class="pj-content">{move || beside.run()}</section>
        </div>
    }
    .into_any()
}
