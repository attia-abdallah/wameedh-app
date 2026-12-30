//! The back of the member card (P0.18, 1373:208354): an easter egg decided on 6 Dec (vision
//! 3.10, identity guide 7). Holding the card half a second turns it over and shows the year
//! its owner joined as resistor bands, on a metal-film resistor soldered into the card's
//! trace. A tap turns it back. Nobody needs it, so nothing in the app mentions it: please
//! don't remove it by accident. Keyboards and screen readers have a button for it.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::i18n::t;

/// The colour code, 0 to 9: the word and the band. Real bands, the same in both themes.
const BANDS: [(&str, &str); 10] = [
    ("band-black", "#232830"),  // resistor
    ("band-brown", "#7A4A2E"),  // resistor
    ("band-red", "#C8453F"),    // resistor
    ("band-orange", "#E0813A"), // resistor
    ("band-yellow", "#E3C045"), // resistor
    ("band-green", "#3F8F5B"),  // resistor
    ("band-blue", "#3B69C4"),   // resistor
    ("band-violet", "#8257B5"), // resistor
    ("band-grey", "#8A8F98"),   // resistor
    ("band-white", "#F4F6FA"),  // resistor
];
/// A metal-film resistor is light blue, the club's own.
const BODY: &str = "#B7D4FA"; // resistor
const SHAPE: &str = "M14 0H50C58 0 60 8 68 8H160C168 8 170 0 178 0H214C222 0 228 6 228 14V58C228 66 222 72 214 72H178C170 72 168 64 160 64H68C60 64 58 72 50 72H14C6 72 0 66 0 58V14C0 6 6 0 14 0Z";
/// Where the four bands start, and their height: the two outer ones are on the caps.
const AT: [(u32, u32, u32); 4] = [(56, 60, 72), (109, 68, 56), (167, 68, 56), (220, 60, 72)];

/// The four digits of the year in YYYY-MM-DD.
pub fn year_digits(since: &str) -> Option<[usize; 4]> {
    let mut digits = [0; 4];
    let mut year = since.get(..4)?.chars();
    for d in &mut digits {
        *d = year.next()?.to_digit(10)? as usize;
    }
    Some(digits)
}

/// What a screen reader says: "2 Red, 0 Black, 2 Red, 5 Green".
fn said(lang: Lang, digits: [usize; 4]) -> String {
    digits
        .map(|d| format!("{d} {}", t(lang, BANDS[d].0, None)))
        .join(if lang == Lang::Ar { "، " } else { ", " })
}

#[component]
pub fn Resistor(digits: [usize; 4]) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let mirrored = move || (ui.lang.get() == Lang::Ar).then_some("translate(297 0) scale(-1 1)");
    let bands = digits
        .into_iter()
        .zip(AT)
        .map(|(d, (x, y, tall))| {
            let (word, colour) = BANDS[d];
            view! {
                <rect x=x y=y width="20" height=tall fill=colour />
                <text class="card-band-digit" x=x + 10 y="188" text-anchor="middle">{d}</text>
                <text class="card-band-name" x=x + 10 y="218" text-anchor="middle">
                    {move || t(ui.lang.get(), word, None)}
                </text>
            }
        })
        .collect_view();
    view! {
        <svg class="card-resistor" viewBox="0 0 297 300" role="img"
            aria-label=move || said(ui.lang.get(), digits)>
            // Arabic starts the trace from the right; the year is read from the left everywhere.
            <g transform=mirrored>
                <path class="card-trace-line" d="M1 1V96H34M262 96H268L296 124V298" />
                <circle class="card-via" cx="1" cy="1" r="5" />
                <circle class="card-via" cx="296" cy="298" r="5" />
            </g>
            <path d=SHAPE transform="translate(34 60)" fill=BODY />
            {bands}
            // Over the bands, so a black one doesn't look like a hole.
            <path d="M14 1.5H50C57 1.5 59 9.5 68 9.5H160C169 9.5 171 1.5 178 1.5H214C221 1.5 226.5 7 226.5 14V58C226.5 65 221 70.5 214 70.5H178C171 70.5 169 62.5 160 62.5H68C59 62.5 57 70.5 50 70.5H14C7 70.5 1.5 65 1.5 58V14C1.5 7 7 1.5 14 1.5Z"
                transform="translate(34 60)" fill="none" stroke=BODY stroke-width="3" />
        </svg>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_year_is_four_bands() {
        assert_eq!(year_digits("2025-10-01"), Some([2, 0, 2, 5]));
        assert_eq!(
            said(Lang::En, [2, 0, 2, 5]),
            "2 Red, 0 Black, 2 Red, 5 Green"
        );
        assert_eq!(
            said(Lang::Ar, [2, 0, 1, 9]),
            "2 أحمر، 0 أسود، 1 بني، 9 أبيض"
        );
        assert_eq!(year_digits(""), None);
        assert_eq!(year_digits("soon"), None);
    }
}
