//! P0.17 Me (Figma 32:3992 phone, 32:4414 PC): visitor 32:4095 (PC 591:3150), account
//! not a member 32:4155, profile not complete 32:4245, loading 32:4339, offline
//! 131:16220, error 131:16325, long text 131:16438. Sign in lives in Me (screen map): a
//! visitor gets Log in and Create an account; an account sees its name, then
//! "@username. L3, group 2" (each part only when it exists), a card while profile
//! questions are left (Finish opens P0.13), and its own rows. What Me last showed is
//! kept on the device, so it opens offline with the offline note on top. Full (a
//! member, 32:3992 / 32:4414): the titles end the line ("... L3, group 2. Media team");
//! on a phone a Member card row opens P0.18, on PC the card stands in its own column and
//! its QR opens full screen. Tickets, certificates and workshops attended fill in with
//! their phases.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::member_card::{
    MemberCard, QrFullScreen, level_parts, my_card_text, title_parts,
};
use crate::screens::shell::InboxBell;
use crate::session::Account;

#[component]
pub fn Me(
    /// Phone: Me draws its own title row with the inbox bell (the shell is bare).
    phone: bool,
    #[prop(into)] inbox: Signal<u32>,
    on_inbox: Callback<()>,
    on_log_in: Callback<()>,
    on_create: Callback<()>,
    /// Finish on the "profile not complete" card: opens P0.13.
    on_finish: Callback<()>,
    /// The Edit profile row: opens P0.19.
    on_edit: Callback<()>,
    /// The Settings row: opens P0.20.
    on_settings: Callback<()>,
    /// The Member card row (phone): opens P0.18.
    #[prop(optional)]
    on_card: Option<Callback<()>>,
    /// The My tickets row: opens P1.06.
    on_tickets: Callback<()>,
    /// The My schedule row: opens P7.10.
    on_schedule: Callback<()>,
    /// The Tasks and tickets row: opens P7.01.
    on_tasks: Callback<()>,
    /// "38 pictures and 3 videos" of theirs (P8.10); no row while there are none.
    #[prop(into)]
    pictures: Signal<Option<String>>,
    on_pictures: Callback<()>,
    /// "2 certificates" of theirs (P4.06).
    #[prop(into)]
    certificates: Signal<Option<String>>,
    on_certificates: Callback<()>,
    /// "5 badges" of theirs (P8.01).
    #[prop(into)]
    badges: Signal<Option<String>>,
    on_badges: Callback<()>,
    /// "Your year, 2026–2027" over "Ready since Mon 28 Jun" (P8.05); no row before one is sent.
    #[prop(into)]
    recap: Signal<Option<(String, String)>>,
    on_recap: Callback<()>,
    /// "3 loans" from the club (P9.09); no row while there are none.
    #[prop(into)]
    loans: Signal<Option<String>>,
    on_loans: Callback<()>,
    /// The project they are on (P6.19), or that they are on none.
    on_project: Callback<()>,
    /// What the club has for projects (P9.11), for who may see it.
    #[prop(into)]
    components: Signal<bool>,
    on_components: Callback<()>,
    /// Meetings (P7.14): there is one to see, or they may call one.
    #[prop(into)]
    meetings: Signal<bool>,
    on_meetings: Callback<()>,
    #[prop(into)] offline: Signal<bool>,
    /// Extra blocks first in Me (the Add to Home Screen card in iPhone Safari).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let none_yet = tr("me-none-yet");
    let nothing = Callback::new(|_| ());
    // The next ticket's name; "None yet" without any.
    let tickets_line = Signal::derive(move || {
        crate::screens::tickets::me_line(ui.lang.get(), account).unwrap_or_else(|| none_yet.get())
    });
    // How many they came to; they are in My tickets, under Past.
    let attended_line = Signal::derive(move || {
        crate::screens::tickets::attended(account).map_or_else(|| none_yet.get(), |n| n.to_string())
    });
    let member = move || {
        account
            .card
            .with(|c| c.as_ref().is_some_and(|c| c.member && c.card.is_some()))
    };
    let number = Signal::derive(move || {
        account
            .card
            .with(|c| c.as_ref().and_then(|c| c.card.clone()).unwrap_or_default())
    });
    let (card_name, card_line, card_since) = my_card_text(account, ui);
    let level_line = move |lang| level_parts(account, lang);
    let titles_line = move |lang| title_parts(account, lang);
    // The debug page `#me-full-qr` opens it at once.
    let qr_open = RwSignal::new(
        cfg!(debug_assertions)
            && window()
                .location()
                .hash()
                .is_ok_and(|h| h.starts_with("#me-") && h.contains("-qr")),
    );

    let visitor = move || {
        view! {
            <p class="me-lead t-body">{tr("me-visitor-lead")}</p>
            <Button label=tr("login-title") on_click=on_log_in />
            <Button label=tr("signup-title") kind=ButtonKind::Secondary on_click=on_create />
            <ListCard>
                <ListRow title=tr("settings") end=RowEnd::Chevron on_click=on_settings />
                <ListRow title=tr("me-about") end=RowEnd::Chevron on_click=nothing />
            </ListCard>
        }
    };
    let signed_in = move || {
        let name = move || {
            account
                .profile
                .with(|p| p.as_ref().map(|p| p.full_name.clone()))
        };
        // "@amina.bk. L3, group 2": each part only when it exists.
        let handle = move || {
            let lang = ui.lang.get();
            account.profile.with(|p| {
                let p = p.as_ref()?;
                let mut parts = Vec::new();
                if let Some(u) = &p.username {
                    parts.push(format!("@{u}"));
                }
                parts.extend(level_line(lang));
                parts.extend(titles_line(lang));
                if parts.is_empty() {
                    return None;
                }
                // An Arabic line that opens with "@name" starts from the right.
                let mark = if lang == wameedh_core::Lang::Ar {
                    "\u{200E}"
                } else {
                    ""
                };
                Some(format!("{mark}{}", parts.sentences()))
            })
        };
        let left = move || account.profile.with(|p| p.as_ref().map_or(0, |p| p.left));
        let left_text = Signal::derive(move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("n", left());
            t(ui.lang.get(), "me-left", Some(&a))
        });
        let loading = move || {
            account.profile.with(Option::is_none) && account.profile_error.with(Option::is_none)
        };
        let error_body = Signal::derive(move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set(
                "code",
                account.profile_error.get().map_or("D-503", |c| c.as_str()),
            );
            t(ui.lang.get(), "me-error-body", Some(&a))
        });
        let card_row = move || {
            (phone && member()).then(|| {
                view! {
                    <ListCard>
                        <ListRow title=tr("me-card") caption=number end=RowEnd::Chevron
                            on_click=on_card.unwrap_or(nothing) />
                    </ListCard>
                }
            })
        };
        let rows = move || {
            view! {
                <Show when=move || { left() > 0 }>
                    <div class="me-left">
                        <p class="t-label-regular">{left_text}</p>
                        <Button label=tr("me-finish") kind=ButtonKind::Quiet on_click=on_finish />
                    </div>
                </Show>
                {card_row}
                <div class="me-group">
                    <SectionHeader title=tr("me-yours") />
                    <ListCard>
                        <Show when=move || recap.with(Option::is_some)>
                            <ListRow title=Signal::derive(move || recap.get().unwrap_or_default().0)
                                caption=Signal::derive(move || recap.get().unwrap_or_default().1)
                                end=RowEnd::Chevron on_click=on_recap />
                        </Show>
                        <ListRow title=tr("me-tickets") caption=tickets_line end=RowEnd::Chevron on_click=on_tickets />
                        <ListRow title=tr("tkt-title") end=RowEnd::Chevron on_click=on_tasks />
                        <ListRow title=tr("sch-title") end=RowEnd::Chevron on_click=on_schedule />
                        <Show when=move || meetings.get()>
                            <ListRow title=tr("mee-meetings") end=RowEnd::Chevron on_click=on_meetings />
                        </Show>
                        <ListRow title=tr("prj-yours") end=RowEnd::Chevron on_click=on_project />
                        <ListRow title=tr("me-certificates") caption=Signal::derive(move || certificates.get().unwrap_or_else(|| none_yet.get()))
                            end=RowEnd::Chevron on_click=on_certificates />
                        <ListRow title=tr("bdg-title") caption=Signal::derive(move || badges.get().unwrap_or_else(|| none_yet.get()))
                            end=RowEnd::Chevron on_click=on_badges />
                        {move || member().then(|| view! {
                            <ListRow title=tr("me-attended") caption=attended_line end=RowEnd::Chevron on_click=on_tickets />
                        })}
                        <Show when=move || pictures.with(Option::is_some)>
                            <ListRow title=tr("mp-title") caption=Signal::derive(move || pictures.get().unwrap_or_default())
                                end=RowEnd::Chevron on_click=on_pictures />
                        </Show>
                        <Show when=move || loans.with(Option::is_some)>
                            <ListRow title=tr("ln-mine") caption=Signal::derive(move || loans.get().unwrap_or_default())
                                end=RowEnd::Chevron on_click=on_loans />
                        </Show>
                        <Show when=move || components.get()>
                            <ListRow title=tr("cp-title") end=RowEnd::Chevron on_click=on_components />
                        </Show>
                    </ListCard>
                </div>
                <div class="me-group">
                    <SectionHeader title=tr("me-account") />
                    <ListCard>
                        <ListRow title=tr("me-edit-profile") end=RowEnd::Chevron on_click=on_edit />
                        <ListRow title=tr("settings") end=RowEnd::Chevron on_click=on_settings />
                    </ListCard>
                </div>
            }
        };
        view! {
            <Show when=move || offline.get()>
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{tr("me-offline")}</span>
                </p>
            </Show>
            <Show when=move || !loading() fallback=|| view! {
                <div class="me-loading">
                    <SkeletonRow /><SkeletonRow /><SkeletonRow /><SkeletonRow /><SkeletonRow />
                </div>
            }>
                <div class="me-identity">
                    {move || name().map(|n| view! { <p class="me-name t-title">{n}</p> })}
                    {move || handle().map(|h| view! { <p class="me-handle t-body">{h}</p> })}
                </div>
                // Offline, what the device remembers stays; otherwise a failed load says so.
                <Show when=move || offline.get() || account.profile_error.with(Option::is_none) fallback=move || view! {
                    // It opens from the device all the same.
                    {card_row}
                    <StateBlock icon=Icon::Alert title=tr("me-error-title") body=error_body
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary
                                on_click=Callback::new(move |_| account.load_profile()) />
                        }.into_any()) />
                }>
                    {rows}
                </Show>
            </Show>
        }
    };

    let column = view! {
        <div class="me-head">
            <h1 class="me-title t-large-title">{tr("tab-me")}</h1>
            {phone.then(|| view! { <InboxBell count=inbox on_click=on_inbox /> })}
        </div>
        {children.map(|c| c())}
        <Show when=move || account.signed_in() fallback=visitor>
            {signed_in}
        </Show>
    };
    if phone {
        return view! { <div class="me">{column}</div> }.into_any();
    }
    // PC (32:4414): Me in a 520 column, the card in its own (R51).
    view! {
        <div class="me-two">
            <div class="me me-pc me-col">{column}</div>
            {move || (account.signed_in() && member()).then(|| view! {
                <div class="me-card-col">
                    <h2 class="t-headline me-card-title">{tr("me-card")}</h2>
                    <MemberCard name=card_name line=card_line number=number since=card_since
                        on_qr=Callback::new(move |_| qr_open.set(true)) />
                </div>
            })}
            <QrFullScreen open=qr_open name=card_name number=number />
        </div>
    }
    .into_any()
}
