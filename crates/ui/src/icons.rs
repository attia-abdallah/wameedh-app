//! The app's icons, copied from the Figma components `Icon/...` on page `1 Components`
//! (exported 11 Dec 2026). 24 px grid; contours 2 px and inner details 1.5 px
//! (`--stroke-contour`, `--stroke-detail`), round caps and joins. They draw in the
//! current text colour, so a theme or state changes them with the text.
//!
//! Icons that point a direction (chevron, send) are mirrored in Arabic by the caller's
//! layout, through the `.icon-flip` class, never by redrawing.

use leptos::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Alert,
    Check,
    Close,
    Plus,
    Chevron,
    /// Pointing back (the previous month): the other way from Chevron.
    ChevronStart,
    ChevronDown,
    More,
    Calendar,
    Room,
    Clock,
    Lock,
    /// Before saving: this answer is still open; it locks once saved (Figma 628:6601).
    LockOpen,
    Offline,
    Qr,
    Inbox,
    Club,
    Manage,
    Me,
    Upload,
    Export,
    Eye,
    Edit,
    At,
    Menu,
    Sidebar,
    People,
    Bulb,
    Seat,
    Certificate,
    Trophy,
    Telegram,
    Instagram,
    Drag,
    Image,
    Text,
    Letter,
    Cards,
    Projects,
    Bell,
    Link,
    Video,
    Star,
    Send,
    List,
    Play,
    Pause,
    FullScreen,
    Bullets,
    Table,
    // Page `0 Identity` (club icons drawn for Wameedh, and common actions).
    Workshop,
    Project,
    /// The club's certificate mark (10:53); `Certificate` is the one from `1 Components`.
    ClubCertificate,
    Media,
    /// Folders in Media (906:59787).
    Folder,
    Member,
    Achievement,
    Lab,
    Component,
    Search,
    Back,
    Share,
    /// GitHub's mark, filled (P3.01, P3.07).
    GitHub,
}

/// Contour stroke (2 px) and detail stroke (1.5 px), as in Figma.
const C: &str = r#"stroke-width="2""#;

impl Icon {
    /// Whether the icon points along the reading direction and so flips in Arabic.
    pub fn is_directional(self) -> bool {
        matches!(
            self,
            Icon::Chevron | Icon::ChevronStart | Icon::Send | Icon::Back
        )
    }

    /// The icon's SVG children (paths), in a 24 x 24 view box.
    pub fn paths(self) -> String {
        let d = r#"stroke-width="1.5""#;
        let dot = r#"fill="currentColor" stroke="none""#;
        match self {
            Icon::Alert => format!(
                r#"<path {C} d="M20.5 12A8.5 8.5 0 1 1 3.5 12A8.5 8.5 0 0 1 20.5 12Z"/><path {C} d="M12 7.5V12.5"/><circle {dot} cx="12" cy="16.2" r="1.1"/>"#
            ),
            Icon::Check => format!(r#"<path {C} d="M5 12.5L9.5 17L19 7.5"/>"#),
            Icon::Close => format!(r#"<path {C} d="M6 6L18 18M18 6L6 18"/>"#),
            Icon::Plus => format!(r#"<path {C} d="M12 5V19M5 12H19"/>"#),
            Icon::Chevron => format!(r#"<path {C} d="M9.5 6L15.5 12L9.5 18"/>"#),
            Icon::ChevronStart => format!(r#"<path {C} d="M14.5 6L8.5 12L14.5 18"/>"#),
            Icon::ChevronDown => format!(r#"<path {C} d="M6 9.5L12 15.5L18 9.5"/>"#),
            Icon::More => format!(
                r#"<circle {dot} cx="6" cy="12" r="1.4"/><circle {dot} cx="12" cy="12" r="1.4"/><circle {dot} cx="18" cy="12" r="1.4"/>"#
            ),
            Icon::Calendar => format!(
                r#"<path {C} d="M6 5.5H18A2 2 0 0 1 20 7.5V18A2 2 0 0 1 18 20H6A2 2 0 0 1 4 18V7.5A2 2 0 0 1 6 5.5Z"/><path {d} d="M8 3.5V7.5M16 3.5V7.5M4 10H20"/>"#
            ),
            Icon::Room => format!(
                r#"<path {C} d="M12 21C12 21 5.5 15.4 5.5 10A6.5 6.5 0 0 1 18.5 10C18.5 15.4 12 21 12 21Z"/><circle {d} cx="12" cy="10" r="2.2"/>"#
            ),
            Icon::Clock => format!(
                r#"<path {C} d="M20.5 12A8.5 8.5 0 1 1 3.5 12A8.5 8.5 0 0 1 20.5 12Z"/><path {d} d="M12 7.5V12L15 14"/>"#
            ),
            Icon::Lock => format!(
                r#"<path {C} d="M7 10.5H17A2 2 0 0 1 19 12.5V18.5A2 2 0 0 1 17 20.5H7A2 2 0 0 1 5 18.5V12.5A2 2 0 0 1 7 10.5Z"/><path {d} d="M8.5 10.5V7.5A3.5 3.5 0 0 1 15.5 7.5V10.5"/>"#
            ),
            Icon::LockOpen => format!(
                r#"<path {C} d="M7 10.5H17A2 2 0 0 1 19 12.5V18.5A2 2 0 0 1 17 20.5H7A2 2 0 0 1 5 18.5V12.5A2 2 0 0 1 7 10.5Z"/><path {d} d="M11 7.5V4.5A3.5 3.5 0 0 1 18 4.5V7.5"/>"#
            ),
            Icon::Offline => format!(
                r#"<path {C} d="M4 4L20 20"/><path {d} d="M8.5 5.6C10.6271 4.48 13.0997 4.2081 15.4194 4.839C17.739 5.47 19.7333 6.9569 21 9M3 9C3.7069 8.3122 4.5166 7.7386 5.4 7.3M6.5 12.5C7.1117 11.7952 7.9084 11.2756 8.8 11M14.5 11.3C15.6052 11.357 16.6604 11.779 17.5 12.5"/><circle {dot} cx="12" cy="17.5" r="1.2"/>"#
            ),
            Icon::Qr => format!(
                r#"<path {C} d="M5 4H9A1 1 0 0 1 10 5V9A1 1 0 0 1 9 10H5A1 1 0 0 1 4 9V5A1 1 0 0 1 5 4ZM15 4H19A1 1 0 0 1 20 5V9A1 1 0 0 1 19 10H15A1 1 0 0 1 14 9V5A1 1 0 0 1 15 4ZM5 14H9A1 1 0 0 1 10 15V19A1 1 0 0 1 9 20H5A1 1 0 0 1 4 19V15A1 1 0 0 1 5 14Z"/><path {d} d="M14 14H16.5V16.5M20 14V20H14M17 20V19"/>"#
            ),
            Icon::Inbox => format!(
                r#"<path {C} d="M4 13.5L6.5 5H17.5L20 13.5V19A1 1 0 0 1 19 20H5A1 1 0 0 1 4 19V13.5Z"/><path {d} d="M4 13.5H8.5L9.5 15.5H14.5L15.5 13.5H20"/>"#
            ),
            Icon::Club => format!(
                r#"<path {C} d="M9.2 16C7.4 13.8 5.5 11.9 5.5 9.4A6.5 6.5 0 0 1 18.5 9.4C18.5 11.9 16.6 13.8 14.8 16"/><path {d} d="M12 16V11.8"/><path {C} d="M9.5 18.8H14.5M10.8 21.3H13.2"/><circle {dot} cx="12" cy="10.8" r="1.1"/>"#
            ),
            Icon::Manage => format!(
                r#"<path {C} d="M4 7H13M17 7H20M4 17H7M11 17H20"/><circle {d} cx="15" cy="7" r="2"/><circle {d} cx="9" cy="17" r="2"/>"#
            ),
            Icon::Me => format!(
                r#"<circle {C} cx="12" cy="8" r="3.5"/><path {C} d="M5 20.5A7 7 0 0 1 19 20.5"/>"#
            ),
            Icon::Upload => format!(
                r#"<path {C} d="M12 15V4.5M16.5 9L12 4.5L7.5 9"/><path {d} d="M4.5 15V18.5A1.5 1.5 0 0 0 6 20H18A1.5 1.5 0 0 0 19.5 18.5V15"/>"#
            ),
            Icon::Export => format!(
                r#"<path {C} d="M12 4.5V15M16.5 10.5L12 15L7.5 10.5"/><path {d} d="M4.5 15V18.5A1.5 1.5 0 0 0 6 20H18A1.5 1.5 0 0 0 19.5 18.5V15"/>"#
            ),
            Icon::Eye => format!(
                r#"<path {C} d="M2.5 12C2.5 12 6 5.5 12 5.5C18 5.5 21.5 12 21.5 12C21.5 12 18 18.5 12 18.5C6 18.5 2.5 12 2.5 12Z"/><circle {d} cx="12" cy="12" r="2.8"/>"#
            ),
            Icon::Edit => {
                format!(r#"<path {C} d="M4 20H8L19 9L15 5L4 16V20Z"/><path {d} d="M13 7L17 11"/>"#)
            }
            Icon::At => format!(
                r#"<circle {d} cx="12" cy="12" r="3.5"/><path {C} d="M15.5 12V13.5A2.5 2.5 0 0 0 20.5 13.5V12A8.5 8.5 0 1 0 17.2 18.7"/>"#
            ),
            Icon::Menu => format!(r#"<path {C} d="M4 7H20M4 12H20M4 17H20"/>"#),
            Icon::Sidebar => format!(
                r#"<path {C} d="M5.5 4.5H18.5A2 2 0 0 1 20.5 6.5V17.5A2 2 0 0 1 18.5 19.5H5.5A2 2 0 0 1 3.5 17.5V6.5A2 2 0 0 1 5.5 4.5Z"/><path {d} d="M9.5 4.5V19.5"/>"#
            ),
            Icon::People => format!(
                r#"<path {C} d="M2.5 20A6.5 6.5 0 0 1 15.5 20M16 4.2A3.5 3.5 0 0 1 16 10.8M18 14.2A6.5 6.5 0 0 1 21.5 20"/><circle {C} cx="9" cy="7.5" r="3.5"/>"#
            ),
            Icon::Bulb => format!(
                r#"<path {C} d="M9 18H15M10 21H14M12 3A6 6 0 0 0 8.4 13.8C9 14.3 9.4 15 9.4 15.8V16H14.6V15.8C14.6 15 15 14.3 15.6 13.8A6 6 0 0 0 12 3Z"/>"#
            ),
            Icon::Seat => {
                format!(r#"<path {C} d="M7 15V20M17 15V20M7 4H17V12H7V4ZM5 12H19V15H5V12Z"/>"#)
            }
            Icon::Certificate => format!(
                r#"<path {C} d="M8 7H16M8 10.5H13M10 15L8.5 21L12 19L15.5 21L14 15M5 3H19V15H5V3Z"/>"#
            ),
            Icon::Trophy => format!(
                r#"<path {C} d="M17 6V4H7V6M17 6V9A5 5 0 0 1 12 14M17 6H20V7A3 3 0 0 1 17 10M12 14A5 5 0 0 1 7 9V6M12 14V17M7 6H4V7A3 3 0 0 0 7 10M12 17H9.5V21M12 17H14.5V21M8 21H16"/>"#
            ),
            Icon::Telegram => format!(
                r#"<path {C} d="M11.5 15L18 20L21 4L3 11L9 13.5M21 4L9 13.5M9 13.5V19L12 15.5"/>"#
            ),
            Icon::Instagram => format!(
                r#"<rect {C} x="3" y="3" width="18" height="18" rx="4"/><circle {C} cx="12" cy="12" r="4"/><circle {C} cx="17.5" cy="6.5" r="0.6"/>"#
            ),
            Icon::Drag => format!(
                r#"<circle {C} cx="9" cy="6" r="1"/><circle {C} cx="15" cy="6" r="1"/><circle {C} cx="9" cy="12" r="1"/><circle {C} cx="15" cy="12" r="1"/><circle {C} cx="9" cy="18" r="1"/><circle {C} cx="15" cy="18" r="1"/>"#
            ),
            Icon::Image => format!(
                r#"<path {C} d="M4 16L9 11L13 15L15.5 12.5L20 17M4 4H20V20H4V4Z"/><circle {C} cx="15.5" cy="9" r="0.9"/>"#
            ),
            Icon::Text => format!(r#"<path {C} d="M5 6H19M5 10H19M5 14H19M5 18H14"/>"#),
            Icon::Letter => format!(r#"<path {C} d="M20 6V18H4V6H20ZM4 6L12 12.5L20 6"/>"#),
            Icon::Cards => format!(
                r#"<path {C} d="M3 5H11V11H3V5ZM13 5H21V11H13V5ZM3 13H11V19H3V13ZM13 13H21V19H13V13Z"/>"#
            ),
            Icon::Projects => format!(
                r#"<path {C} transform="translate(4 4)" d="M6 3V0M10 3V0M6 16V13M10 16V13M3 6H0M3 10H0M16 6H13M16 10H13M3 3H13V13H3V3Z"/>"#
            ),
            Icon::Bell => format!(
                r#"<path {C} transform="translate(4.5 5)" d="M5.5 15.5H9.5M1.5 11V6A6 6 0 0 1 13.5 6V11L15 13H0L1.5 11Z"/>"#
            ),
            Icon::Link => format!(
                r#"<path {C} transform="translate(4.1195 4.1195)" d="M5.8805 9.8805A4 4 0 0 0 11.5805 9.8805L14.5805 6.8805A4.03 4.03 0 0 0 8.8805 1.1805L7.8805 2.1805M9.8805 5.8805A4 4 0 0 0 4.1805 5.8805L1.1805 8.8805A4.03 4.03 0 0 0 6.8805 14.5805L7.8805 13.5805"/>"#
            ),
            Icon::Video => format!(
                r#"<path {C} transform="translate(3 6)" d="M13 4L18 1V11L13 8M0 0H13V12H0V0Z"/>"#
            ),
            Icon::Star => format!(
                r#"<path {C} transform="translate(3.2 3)" d="M8.8 0L11.5 5.6L17.6 6.5L13.2 10.8L14.2 16.9L8.8 14L3.4 16.9L4.4 10.8L0 6.5L6.1 5.6L8.8 0Z"/>"#
            ),
            Icon::Send => format!(
                r#"<path {C} transform="translate(3 3)" d="M18 0L0 7.5L7 10.5M18 0L10 17.5L7 10.5M18 0L7 10.5"/>"#
            ),
            Icon::List => format!(
                r#"<path {C} transform="translate(3.5 6)" d="M0 0H0.01M5 0H17M0 6H0.01M5 6H17M0 12H0.01M5 12H17"/>"#
            ),
            Icon::Play => {
                format!(r#"<path {C} transform="translate(7 5)" d="M0 0L12 7L0 14V0Z"/>"#)
            }
            Icon::Pause => format!(r#"<path {C} transform="translate(8 5)" d="M0 0V14M8 0V14"/>"#),
            Icon::FullScreen => format!(
                r#"<path {C} transform="translate(4 4)" d="M0 5V0H5M11 0H16V5M16 11V16H11M5 16H0V11"/>"#
            ),
            Icon::Bullets => format!(
                r#"<path {C} transform="translate(4 5)" d="M0 0H0.01M5 0H16M0 6H0.01M5 6H16M0 12H0.01M5 12H16"/>"#
            ),
            Icon::Table => format!(
                r#"<path {C} transform="translate(4 5)" d="M0 5H16M0 10H16M6 0V14M0 0H16V14H0V0Z"/>"#
            ),
            Icon::Workshop => format!(
                r#"<path {C} transform="translate(3.5 5.5)" d="M2 0H15A2 2 0 0 1 17 2V11A2 2 0 0 1 15 13H2A2 2 0 0 1 0 11V2A2 2 0 0 1 2 0Z"/><path {d} d="M7 14.5H11L14 11.5H17"/><circle {dot} cx="7" cy="14.5" r="1.2"/><circle {d} cx="17" cy="11.5" r="1.1"/>"#
            ),
            Icon::Project => format!(
                r#"<path {C} d="M8 6H16A2 2 0 0 1 18 8V16A2 2 0 0 1 16 18H8A2 2 0 0 1 6 16V8A2 2 0 0 1 8 6Z"/><path {d} transform="translate(2.5 2.5)" d="M7 0V3.5M12 0V3.5M7 15.5V19M12 15.5V19M0 7H3.5M0 12H3.5M15.5 7H19M15.5 12H19"/>"#
            ),
            Icon::ClubCertificate => format!(
                r#"<path {C} transform="translate(5 3.5)" d="M0 0H14V11L7 17L0 11V0Z"/><path {d} d="M9 9H15M9 12.5H13"/>"#
            ),
            Icon::Media => format!(
                r#"<path {C} transform="translate(3 4)" d="M3 0H15C17 0 18 1 18 3V13C18 15 17 16 15 16H3C1 16 0 15 0 13V3C0 1 1 0 3 0Z"/><path {d} transform="translate(4 9)" d="M0 5.5L5 0L9 4L11.5 1.5L16 6"/><circle {dot} cx="16.5" cy="8.5" r="1.5"/>"#
            ),
            Icon::Folder => format!(
                r#"<path {d} transform="translate(1 3)" d="M0 3C0 1.3 1.3 0 3 0H8L11 3H19C20.7 3 22 4.3 22 6V15C22 16.7 20.7 18 19 18H3C1.3 18 0 16.7 0 15V3Z"/>"#
            ),
            Icon::Member => format!(
                r#"<circle {C} cx="12" cy="8" r="3.5"/><path {C} d="M5 20.5A7 7 0 0 1 19 20.5"/>"#
            ),
            Icon::Achievement => format!(
                r#"<circle {C} cx="12" cy="14.5" r="5.5"/><path {d} transform="translate(6 3.5)" d="M2.5 6.7L0 0H4L6 4.5L8 0H12L9.5 6.7"/>"#
            ),
            Icon::Lab => format!(
                r#"<path {C} transform="translate(5 3.5)" d="M5 0V6L0 16H14L9 6V0"/><path {d} transform="translate(7.5 3.5)" d="M1 0H8M0 11.5H9"/>"#
            ),
            Icon::Component => format!(
                r#"<path {C} d="M8.5 8.5H15.5A2 2 0 0 1 17.5 10.5V13.5A2 2 0 0 1 15.5 15.5H8.5A2 2 0 0 1 6.5 13.5V10.5A2 2 0 0 1 8.5 8.5Z"/><path {d} transform="translate(2.5 8.5)" d="M0 3.5H4M15 3.5H19M7.5 0V7M11 0V7"/>"#
            ),
            Icon::Search => format!(
                r#"<circle {C} cx="10.5" cy="10.5" r="6"/><path {C} d="M15 15L20.5 20.5"/>"#
            ),
            Icon::GitHub => r#"<path fill="currentColor" transform="scale(1.2)" d="M10 1.25C7.90618 1.23007 5.87463 1.96167 4.27424 3.31195C2.67384 4.66223 1.61074 6.54166 1.27795 8.60897C0.945165 10.6763 1.36477 12.7944 2.46057 14.5787C3.55637 16.363 5.2557 17.6952 7.25001 18.3333C7.66667 18.4167 7.83334 18.1667 7.83334 17.9167V16.4167C5.41667 16.9167 4.91667 15.25 4.91667 15.25C4.50001 14.25 3.91667 14 3.91667 14C3.08334 13.4167 4.00001 13.4167 4.00001 13.4167C4.83334 13.5 5.33334 14.3333 5.33334 14.3333C6.08334 15.6667 7.41667 15.3333 7.91667 15.0833C8.00001 14.5 8.25001 14.0833 8.50001 13.9167C6.58334 13.6667 4.50001 12.9167 4.50001 9.58333C4.50001 8.66667 4.83334 7.83333 5.41667 7.25C5.33334 7 5.00001 6.08333 5.50001 4.91667C5.50001 4.91667 6.25001 4.66667 7.91667 5.83333C9.33585 5.45121 10.8308 5.45121 12.25 5.83333C13.9167 4.66667 14.6667 4.91667 14.6667 4.91667C15.1667 6.08333 14.8333 7 14.75 7.25C15.3333 7.83333 15.6667 8.66667 15.6667 9.58333C15.6667 12.9167 13.5833 13.6667 11.6667 13.9167C12 14.1667 12.25 14.75 12.25 15.5833V18.0833C12.25 18.3333 12.4167 18.5833 12.8333 18.5C15.0346 18.0326 16.9712 16.7351 18.2406 14.877C19.5101 13.0189 20.015 10.7432 19.6502 8.52263C19.2855 6.30205 18.0793 4.30736 16.2821 2.95299C14.485 1.59863 12.2351 0.988724 10 1.25Z"/>"#
                .to_string(),
            Icon::Back => {
                format!(r#"<path {C} transform="translate(4.5 6)" d="M15 6H0M0 6L6 0M0 6L6 12"/>"#)
            }
            Icon::Share => format!(
                r#"<path {C} transform="translate(7.5 3.5)" d="M4.5 0V11M4.5 0L0 4.5M4.5 0L9 4.5"/><path {d} transform="translate(5 12.5)" d="M0 0V6.5A1.5 1.5 0 0 0 1.5 8H12.5A1.5 1.5 0 0 0 14 6.5V0"/>"#
            ),
        }
    }
}

/// An icon at `size` px (24 by default). Decorative unless `label` is given, in which
/// case screen readers read the label (design-rules 21).
#[component]
pub fn IconView(
    icon: Icon,
    #[prop(optional)] size: Option<u32>,
    #[prop(optional, into)] label: Option<String>,
) -> impl IntoView {
    let size = size.unwrap_or(24).to_string();
    let class = if icon.is_directional() {
        "icon icon-flip"
    } else {
        "icon"
    };
    let hidden = label.is_none().then_some("true");
    view! {
        <svg
            class=class
            width=size.clone()
            height=size
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-linecap="round"
            stroke-linejoin="round"
            role=label.as_ref().map(|_| "img")
            aria-label=label
            aria-hidden=hidden
            inner_html=icon.paths()
        ></svg>
    }
}
