//! P0.18 Member card (phone 73:26282; PC in Me, 32:4414; QR full screen on PC 73:26573;
//! loading 131:16859, offline 131:17154, long text 131:17451). A 345 card, 24 in, radius
//! 24: the small mark, "Member", the name (24/32, wraps), "L3, group 2. Media team", the
//! copper trace with its two vias, the number in Plex Mono 48/52, "Since October 2025",
//! the QR on a white plate (248 code, 25 around, 20 under) and "Show at the door".
//! R21: one QR per person, the card's; it holds the account's own code, which check-in reads,
//! and the number until that code is there.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use qrcode::{Color, QrCode};
use wameedh_core::Lang;
use wameedh_core::date::Day;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::card_back::{Resistor, year_digits};
use crate::screens::people::title_name;
use crate::session::Account;

/// How many modules wide the QR is, and one SVG path with a unit square per dark one.
pub fn qr_path(text: &str) -> Option<(usize, String)> {
    let code = QrCode::new(text.as_bytes()).ok()?;
    let w = code.width();
    let mut d = String::new();
    for (i, c) in code.to_colors().into_iter().enumerate() {
        if c == Color::Dark {
            d.push_str(&format!("M{} {}h1v1h-1z", i % w, i / w));
        }
    }
    Some((w, d))
}

/// The same as a picture, no quiet zone (the plate is the margin).
pub fn qr_svg(text: &str) -> String {
    let Some((w, d)) = qr_path(text) else {
        return String::new();
    };
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {w}\" shape-rendering=\"crispEdges\" role=\"img\"><path d=\"{d}\" fill=\"#0b1018\"/></svg>"
    )
}

/// "L3, group 2" (each part only when answered).
pub fn level_parts(account: Account, lang: Lang) -> Vec<String> {
    account.profile.with(|p| {
        let Some(p) = p.as_ref() else {
            return Vec::new();
        };
        match (&p.level, &p.group) {
            (Some(l), Some(g)) => {
                let mut a = FluentArgs::new();
                a.set("level", l.clone());
                a.set("group", g.clone());
                vec![t(lang, "me-level-group", Some(&a))]
            }
            (Some(l), None) => vec![l.clone()],
            (None, Some(g)) => {
                let mut a = FluentArgs::new();
                a.set("group", g.clone());
                vec![t(lang, "me-group", Some(&a))]
            }
            (None, None) => Vec::new(),
        }
    })
}

/// The titles held club-wide, not Member or App admin: "Media team, Vice president".
pub fn title_parts(account: Account, lang: Lang) -> Option<String> {
    account.card.with(|c| {
        let c = c.as_ref()?;
        (!c.titles.is_empty()).then(|| {
            c.titles
                .iter()
                .map(|x| title_name(lang, x.builtin.as_deref(), &x.name))
                .collect::<Vec<_>>()
                .join(if lang == Lang::Ar { "، " } else { ", " })
        })
    })
}

/// The card's name, line ("L3, group 2. Media team") and since, from the account.
pub fn my_card_text(
    account: Account,
    ui: Ui,
) -> (Signal<String>, Signal<Option<String>>, Signal<String>) {
    let name = Signal::derive(move || {
        account
            .profile
            .with(|p| p.as_ref().map(|p| p.full_name.clone()).unwrap_or_default())
    });
    let line = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut parts = level_parts(account, lang);
        parts.extend(title_parts(account, lang));
        (!parts.is_empty()).then(|| parts.sentences())
    });
    let since = Signal::derive(move || {
        account
            .card
            .with(|c| c.as_ref().map(|c| c.since.clone()).unwrap_or_default())
    });
    (name, line, since)
}

/// "Since October 2025".
fn since_line(lang: Lang, since: &str) -> String {
    let month = Day::parse(since)
        .map(|d| d.month_year(lang))
        .unwrap_or_else(|| since.to_string());
    let mut a = FluentArgs::new();
    a.set("month", month);
    t(lang, "card-since", Some(&a))
}

/// How long the card is held before it turns over, and how far a finger may slip.
const HOLD: std::time::Duration = std::time::Duration::from_millis(500);
const SLIP: f64 = 10.0;

/// The card starts turned over (`#card-back`).
#[cfg(debug_assertions)]
#[derive(Clone, Copy)]
pub struct TurnedOver;

fn starts_turned() -> bool {
    #[cfg(debug_assertions)]
    return use_context::<TurnedOver>().is_some();
    #[cfg(not(debug_assertions))]
    false
}

#[component]
pub fn MemberCard(
    #[prop(into)] name: Signal<String>,
    /// "L3, group 2. Media team".
    #[prop(into)]
    line: Signal<Option<String>>,
    /// W-0142.
    #[prop(into)]
    number: Signal<String>,
    /// YYYY-MM-DD.
    #[prop(into)]
    since: Signal<String>,
    /// On PC the QR opens full screen (R20).
    #[prop(optional)]
    on_qr: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let qr = move || qr_svg(&account.qr().unwrap_or_else(|| number.get()));
    let plate = move || match on_qr {
        Some(cb) => view! {
            <button type="button" class="card-plate card-plate-button"
                aria-label=move || t(ui.lang.get(), "card-qr-open", None)
                on:click=move |_| cb.run(())>
                <span class="card-qr" inner_html=qr></span>
            </button>
        }
        .into_any(),
        None => view! {
            <div class="card-plate"><span class="card-qr" inner_html=qr></span></div>
        }
        .into_any(),
    };
    // The easter egg (card_back.rs): held, the card turns over; a tap turns it back.
    let turned = RwSignal::new(starts_turned());
    let moved = RwSignal::new(false);
    let face = NodeRef::<leptos::html::Article>::new();
    let tall = RwSignal::new(None::<i32>);
    let digits = Memo::new(move |_| since.with(|s| year_digits(s)));
    let turn = move || {
        if digits.get_untracked().is_none() {
            return;
        }
        // Both faces are the same size.
        if !turned.get_untracked() {
            tall.set(face.get_untracked().map(|a| a.offset_height()));
        }
        moved.set(true);
        turned.update(|x| *x = !*x);
    };
    let press = StoredValue::new(None::<(TimeoutHandle, f64, f64)>);
    // The hold just turned it: the finger that lifts isn't a tap.
    let held = StoredValue::new(false);
    let let_go = move || {
        if let Some((timer, _, _)) = press.try_get_value().flatten() {
            timer.clear();
            press.set_value(None);
        }
    };
    on_cleanup(let_go);
    let down = move |ev: leptos::ev::PointerEvent| {
        let_go();
        held.set_value(false);
        if ev.button() != 0 || turned.get_untracked() {
            return;
        }
        let timer = set_timeout_with_handle(
            move || {
                press.set_value(None);
                held.set_value(true);
                turn();
            },
            HOLD,
        );
        if let Ok(timer) = timer {
            press.set_value(Some((
                timer,
                f64::from(ev.client_x()),
                f64::from(ev.client_y()),
            )));
        }
    };
    let slipped = move |ev: leptos::ev::PointerEvent| {
        if let Some((_, x, y)) = press.get_value()
            && (f64::from(ev.client_x()) - x).hypot(f64::from(ev.client_y()) - y) > SLIP
        {
            let_go();
        }
    };
    let tapped = move |_| {
        if !held.get_value() && turned.get_untracked() {
            turn();
        }
        held.set_value(false);
    };
    let front = move || {
        view! {
            {move || line.get().map(|l| view! { <p class="card-line t-body">{l}</p> })}
            // Figma's trace (297 by 80): down, along, a 45° step, along; a via at each end.
            <svg class="card-trace" viewBox="0 0 297 80" aria-hidden="true">
                <path class="card-trace-line" d="M1 1V40H140L178 78H296" />
                <circle class="card-via" cx="1" cy="1" r="5" />
                <circle class="card-via" cx="296" cy="78" r="5" />
            </svg>
            <p class="card-number">{number}</p>
            <p class="card-since t-caption">{move || since_line(ui.lang.get(), &since.get())}</p>
            {plate}
            <p class="card-door t-caption">{move || t(ui.lang.get(), "card-door", None)}</p>
        }
    };
    let back = move || {
        view! {
            {move || digits.get().map(|digits| view! { <Resistor digits=digits /> })}
            <p class="card-since t-caption">{move || since_line(ui.lang.get(), &since.get())}</p>
        }
    };
    view! {
        <article class="card" node_ref=face
            class:card-back=turned
            class:card-turned=move || moved.get() && turned.get()
            class:card-returned=move || moved.get() && !turned.get()
            style:min-block-size=move || tall.get().map(|h| format!("{h}px"))
            on:pointerdown=down on:pointermove=slipped
            on:pointerup=move |_| let_go() on:pointercancel=move |_| let_go()
            on:pointerleave=move |_| let_go()
            // A long press on a phone would open the browser's menu.
            on:contextmenu=move |ev| {
                if held.get_value() || press.with_value(Option::is_some) {
                    ev.prevent_default();
                }
            }
            on:click=tapped>
            <IconView icon=Icon::Bulb size=24 />
            <p class="card-kind t-label">{move || t(ui.lang.get(), "card-member", None)}</p>
            <h2 class="card-name t-title">{name}</h2>
            <Show when=move || turned.get() fallback=front>{back}</Show>
            // For a keyboard or a screen reader: seen only while it has the focus.
            <button type="button" class="card-turn t-label" on:click=move |ev| {
                ev.stop_propagation();
                turn();
            }>
                {move || t(ui.lang.get(), if turned.get() { "card-turn-back" } else { "card-turn" }, None)}
            </button>
        </article>
    }
}

/// Loading (131:16859): the card's frame with a block and two bars.
#[component]
pub fn MemberCardLoading() -> impl IntoView {
    view! {
        <div class="card card-loading" aria-busy="true">
            <span class="card-skel-block"></span>
            <span class="card-skel-bar"></span>
            <span class="card-skel-bar card-skel-short"></span>
        </div>
    }
}

/// The phone screen (73:26282): back, the offline note when offline, the card. It shows
/// what the device remembers, so it opens offline; loading only before the first read.
#[component]
pub fn MemberCardScreen(
    #[prop(into)] offline: Signal<bool>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let (name, line, since) = my_card_text(account, ui);
    let number = move || {
        account
            .card
            .with(|c| c.as_ref().and_then(|c| c.card.clone()))
    };
    view! {
        <div class="card-screen">
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <div class="card-body">
                <Show when=move || offline.get()>
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 /><span>{tr("card-offline")}</span>
                    </p>
                </Show>
                {move || match number() {
                    Some(n) => view! {
                        <MemberCard name=name line=line number=n since=since />
                    }
                    .into_any(),
                    None => view! { <MemberCardLoading /> }.into_any(),
                }}
            </div>
        </div>
    }
}

/// On PC the QR full screen (73:26573): a 468 white plate over a 72% scrim, the number
/// and the name under it, Close. Escape closes it too.
#[component]
pub fn QrFullScreen(
    open: RwSignal<bool>,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] number: Signal<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let _esc = window_event_listener(leptos::ev::keydown, move |e| {
        if e.key() == "Escape" {
            open.set(false);
        }
    });
    view! {
        <Show when=move || open.get()>
            <div class="qr-full" role="dialog" aria-modal="true" aria-label=move || number.get()>
                <div class="qr-full-plate"><span class="card-qr" inner_html=move || qr_svg(&account.qr().unwrap_or_else(|| number.get()))></span></div>
                <p class="qr-full-number">{number}</p>
                <p class="qr-full-name t-body">{name}</p>
                <Button label=tr("card-close") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| open.set(false)) />
            </div>
        </Show>
    }
}
