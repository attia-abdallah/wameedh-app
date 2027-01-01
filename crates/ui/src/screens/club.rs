//! P6.01 Club (Figma 186:34158; PC 186:34655): the tab's own list, and on PC the page it opens
//! beside it, 400 to its left. What isn't built yet, or isn't for the person, has no row.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{ListCard, ListRow, RowEnd};
use crate::i18n::t;
use crate::screens::shell::InboxBell;

/// What Club shows over its list (phone) or beside it (PC). Components has its own section.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ClubPage {
    #[default]
    List,
    Boards,
    About,
    /// The first-year guide, or one of its parts.
    Guide(Option<&'static str>),
}

#[derive(Clone, Copy)]
pub struct ClubRows {
    pub signed_in: Signal<bool>,
    /// There is a meeting to see, or to call.
    pub meetings: Signal<bool>,
    /// The list of components has something for them.
    pub components: Signal<bool>,
    /// It is the page beside the list.
    pub components_open: Signal<bool>,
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
    let list = move || {
        view! {
            <ListCard>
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
                <ListRow title=tr("alumni-name") end=RowEnd::Chevron on_click=acts.alumni />
                <ListRow title=tr("clb-about") selected=on(|p| matches!(p, ClubPage::About | ClubPage::List)) end=RowEnd::Chevron on_click=to(ClubPage::About) />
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
                {list()}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="pj pc-main pj-pc">
            <section class="pj-hub" aria-label=tr("tab-club")>
                <h2 class="t-title">{tr("tab-club")}</h2>
                {list()}
            </section>
            <section class="pj-content">{move || beside.run()}</section>
        </div>
    }
    .into_any()
}
