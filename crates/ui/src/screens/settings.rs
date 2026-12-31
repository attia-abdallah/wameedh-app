//! P0.20 Settings (Figma 32:4619 phone, 135:29685 PC; logged out, undo 131:15920 / 676:117438; offline
//! 131:15967). Display: the three languages, each written in itself, and two theme
//! tiles that preview the real colours; one tap applies and is remembered (decision
//! 11 Dec, direction B). Notifications by type, then the linked accounts (R10:
//! Telegram, Discord, GitHub with their logos, all optional). About: the privacy
//! contact, the terms (a 404 page for now), the version, and Log out, which logs out
//! at once and offers Undo for 6 seconds (decision 12 Dec, rule 318: undo, not "are
//! you sure"; Figma "logged out, undo"). A visitor sees Display and About without Log out. Offline,
//! theme and language still change at once; the note says the rest waits.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{IconButton, ListCard, ListRow, RowEnd, SectionHeader};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::prefs::{self, Theme};

const LANGS: [Lang; 3] = [Lang::En, Lang::Fr, Lang::Ar];
/// The club's contact for privacy questions (CLAUDE.md: privacy is a contact email).
pub const PRIVACY_EMAIL: &str = "wameedh.sc@gmail.com";

/// Telegram (P2.16) and Discord (P2.22) wait for the bots only abdallah can create (24 Dec):
/// until they link something, their rows don't show.
const BOTS: bool = false;

/// The brand logos of the linked accounts, filled, 20 px (Figma "Telegram logo" and
/// the others inside 32:4619). They draw in the text colour.
fn brand_logo(kind: &'static str) -> impl IntoView {
    let d = match kind {
        "telegram" => {
            "M18.25 3.58333L15.5833 16.1667C15.4167 17 14.8333 17.25 14.1667 16.8333L10.1667 13.9167L8.25 15.75C8 16 7.83333 16.1667 7.41667 16.1667L7.66667 12.0833L15.0833 5.41667C15.4167 5.16667 15 5 14.5833 5.25L5.41667 11L1.5 9.75C0.666667 9.5 0.666667 8.91667 1.66667 8.5L17.1667 2.5C17.9167 2.25 18.5 2.66667 18.25 3.58333Z"
        }
        "discord" => {
            "M16.0833 4.41667C14.9421 3.89864 13.7371 3.53435 12.5 3.33333L12.0833 4.25C10.7307 4.0349 9.35261 4.0349 8 4.25L7.58333 3.33333C6.34623 3.53435 5.14126 3.89864 4 4.41667C1.66667 7.83333 1.08333 11.1667 1.33333 14.4167C2.63667 15.4118 4.10289 16.1731 5.66667 16.6667L6.58333 15.1667C6.08333 15 5.58333 14.75 5.16667 14.4167L5.5 14.1667C6.87755 14.8311 8.38726 15.1761 9.91667 15.1761C11.4461 15.1761 12.9558 14.8311 14.3333 14.1667L14.6667 14.4167C14.25 14.75 13.75 15 13.25 15.1667L14.1667 16.6667C15.7304 16.1731 17.1967 15.4118 18.5 14.4167C18.8333 10.6667 17.9167 7.33333 16.0833 4.41667ZM7.08333 12.4167C6.25 12.4167 5.5 11.5833 5.5 10.5833C5.5 9.58333 6.16667 8.75 7.08333 8.75C8 8.75 8.66667 9.58333 8.66667 10.5833C8.66667 11.5833 8 12.4167 7.08333 12.4167ZM12.9167 12.4167C12.0833 12.4167 11.3333 11.5833 11.3333 10.5833C11.3333 9.58333 12 8.75 12.9167 8.75C13.8333 8.75 14.5 9.58333 14.5 10.5833C14.5 11.5833 13.8333 12.4167 12.9167 12.4167Z"
        }
        _ => {
            "M10 1.25C7.90617 1.23007 5.87462 1.96167 4.27423 3.31195C2.67384 4.66223 1.61073 6.54166 1.27794 8.60897C0.945157 10.6763 1.36476 12.7944 2.46056 14.5787C3.55636 16.363 5.25569 17.6952 7.25 18.3333C7.66667 18.4167 7.83333 18.1667 7.83333 17.9167V16.4167C5.41667 16.9167 4.91667 15.25 4.91667 15.25C4.5 14.25 3.91667 14 3.91667 14C3.08333 13.4167 4 13.4167 4 13.4167C4.83333 13.5 5.33333 14.3333 5.33333 14.3333C6.08333 15.6667 7.41667 15.3333 7.91667 15.0833C8 14.5 8.25 14.0833 8.5 13.9167C6.58333 13.6667 4.5 12.9167 4.5 9.58333C4.5 8.66667 4.83333 7.83333 5.41667 7.25C5.33333 7 5 6.08333 5.5 4.91667C5.5 4.91667 6.25 4.66667 7.91667 5.83333C9.33584 5.45121 10.8308 5.45121 12.25 5.83333C13.9167 4.66667 14.6667 4.91667 14.6667 4.91667C15.1667 6.08333 14.8333 7 14.75 7.25C15.3333 7.83333 15.6667 8.66667 15.6667 9.58333C15.6667 12.9167 13.5833 13.6667 11.6667 13.9167C12 14.1667 12.25 14.75 12.25 15.5833V18.0833C12.25 18.3333 12.4167 18.5833 12.8333 18.5C15.0346 18.0326 16.9711 16.7351 18.2406 14.877C19.5101 13.0189 20.015 10.7432 19.6502 8.52263C19.2855 6.30205 18.0792 4.30736 16.2821 2.95299C14.485 1.59863 12.2351 0.988724 10 1.25Z"
        }
    };
    view! {
        <svg class="brand-logo" width="20" height="20" viewBox="0 0 20 20" aria-hidden="true">
            <path d=d fill="currentColor" />
        </svg>
    }
}

#[component]
pub fn Settings(
    #[prop(into)] signed_in: Signal<bool>,
    #[prop(into)] offline: Signal<bool>,
    /// Just logged out: "You're logged out. Undo" shows.
    #[prop(into)]
    logged_out: Signal<bool>,
    /// Workshops you applied to, new ones, club news; and why one went back.
    switches: [RwSignal<bool>; 3],
    #[prop(into)] failed: Signal<Option<String>>,
    on_undo: Callback<()>,
    on_back: Callback<()>,
    on_terms: Callback<()>,
    on_github: Callback<()>,
    /// The GitHub account linked, once there is one.
    #[prop(optional, into)]
    github: Signal<Option<String>>,
    on_sign_out: Callback<()>,
    /// The last row: P0.21 Delete account.
    on_delete: Callback<()>,
    /// The app admin sees The app: Profile questions and Fonts (15 Dec, Figma 715:158082).
    #[prop(optional, into)]
    app_admin: Signal<bool>,
    #[prop(optional)] on_fonts: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let nothing = Callback::new(|_| ());

    let pick_lang = move |l: Lang| {
        ui.lang.set(l);
        prefs::store_lang(l);
    };
    let pick_theme = move |th: Theme| {
        ui.theme.set(th);
        prefs::store_theme(th);
    };
    let langs = LANGS
        .map(|l| {
            view! {
                <button type="button" class="settings-lang t-label"
                    aria-pressed=move || if ui.lang.get() == l { "true" } else { "false" }
                    on:click=move |_| pick_lang(l)>
                    <span lang=l.tag()>{l.native_name()}</span>
                </button>
            }
        })
        .collect_view();
    let tile = move |th: Theme, name: &'static str| {
        view! {
            <button type="button" class="theme-tile"
                aria-pressed=move || if ui.theme.get() == th { "true" } else { "false" }
                on:click=move |_| pick_theme(th)>
                // The preview is drawn in that theme's own colours.
                <span class="theme-preview" data-theme=th.attr() aria-hidden="true">
                    <span class="theme-bar" />
                    <span class="theme-card"><span /><span /></span>
                    <span class="theme-accent" />
                </span>
                <span class="theme-name t-label">
                    {tr(name)}
                    <Show when=move || ui.theme.get() == th>
                        <IconView icon=Icon::Check size=16 />
                    </Show>
                </span>
            </button>
        }
    };

    let [applied, fresh, news] = switches;
    let not_saved = move || {
        failed.get().map(|code| {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "settings-not-saved", Some(&a))}</span>
                </p>
            }
        })
    };
    let version = Signal::derive(move || {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("v", env!("CARGO_PKG_VERSION"));
        t(ui.lang.get(), "settings-version", Some(&a))
    });
    let email = Signal::stored(PRIVACY_EMAIL.to_string());
    let write = Callback::new(|_| {
        let _ = window()
            .location()
            .set_href(&format!("mailto:{PRIVACY_EMAIL}"));
    });
    let link =
        move |kind: &'static str, title: Signal<String>, value: &'static str, cb: Callback<()>| {
            view! {
                <div class="settings-link">
                    {brand_logo(kind)}
                    <ListRow title=title end=RowEnd::Value(tr(value)) on_click=cb />
                </div>
            }
        };
    view! {
        <div class="settings">
            <nav class="auth-nav settings-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <div class="settings-body">
                <div class="settings-column">
                    <h1 class="settings-title t-large-title">{tr("settings")}</h1>
                    <Show when=move || logged_out.get()>
                        <p class="form-message form-message-success t-label-regular" role="status">
                            <IconView icon=Icon::Check size=18 />
                            <span>
                                {tr("settings-logged-out")}" "
                                <button type="button" class="message-action" on:click=move |_| on_undo.run(())>
                                    {tr("settings-undo")}
                                </button>
                            </span>
                        </p>
                    </Show>
                    <Show when=move || offline.get()>
                        <p class="form-message t-label-regular" role="status">
                            <IconView icon=Icon::Offline size=18 />
                            <span>{tr("settings-offline")}</span>
                        </p>
                    </Show>
                    <SectionHeader title=tr("settings-display") />
                    <div class="settings-display">
                        <p class="settings-label t-label" id="settings-language">{tr("settings-language")}</p>
                        <div class="settings-langs" role="group" aria-labelledby="settings-language">{langs}</div>
                        <p class="settings-label settings-theme-label t-label" id="settings-theme">{tr("settings-theme")}</p>
                        <div class="settings-themes" role="group" aria-labelledby="settings-theme">
                            {tile(Theme::Night, "settings-night")}
                            {tile(Theme::Frostlight, "settings-frostlight")}
                        </div>
                    </div>
                    <Show when=move || signed_in.get()>
                        <SectionHeader title=tr("settings-notifications") />
                        {not_saved}
                        <ListCard>
                            <ListRow title=tr("settings-applied") end=RowEnd::Switch(applied) />
                            <ListRow title=tr("settings-new") end=RowEnd::Switch(fresh) />
                            <ListRow title=tr("settings-news") end=RowEnd::Switch(news) />
                            {BOTS.then(|| view! {
                                {link("telegram", tr("contact-telegram"), "settings-link", nothing)}
                                {link("discord", Signal::stored("Discord".to_string()), "settings-discord-join", nothing)}
                            })}
                            <div class="settings-link">
                                {brand_logo("github")}
                                <ListRow title=tr("contact-github") on_click=on_github
                                    end=RowEnd::Value(Signal::derive(move || {
                                        github.get().unwrap_or_else(|| t(ui.lang.get(), "settings-link", None))
                                    })) />
                            </div>
                        </ListCard>
                    </Show>
                    <Show when=move || signed_in.get() && app_admin.get()>
                        <SectionHeader title=tr("settings-the-app") />
                        <ListCard>
                            <ListRow title=tr("fonts-title") end=RowEnd::Chevron
                                on_click=on_fonts.unwrap_or(nothing) />
                        </ListCard>
                    </Show>
                    <SectionHeader title=tr("settings-about") />
                    <ListCard>
                        <ListRow title=tr("settings-privacy") end=RowEnd::Value(email) on_click=write />
                        <ListRow title=tr("settings-terms") end=RowEnd::Chevron on_click=on_terms />
                        <ListRow title=tr("settings-app") end=RowEnd::Value(version) on_click=nothing />
                        <Show when=move || signed_in.get()>
                            <ListRow title=tr("settings-log-out") destructive=true end=RowEnd::Nothing
                                on_click=on_sign_out />
                            <ListRow title=tr("settings-delete") destructive=true end=RowEnd::Nothing
                                on_click=on_delete />
                        </Show>
                    </ListCard>
                </div>
            </div>
        </div>
    }
}
