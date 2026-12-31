//! The certificate drawn on screen: the uploaded page, or the standard one's paper, and the
//! zones on it, each where and how the server prints it (`server/draw`): what changes there
//! changes here. One point is `--u`, so the sheet is the same at every width. A certificate
//! is in English and laid out left to right in every language of the app (R52).

use std::collections::HashMap;

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::certificates::{Font, Layout, Run, Zone};

use crate::screens::member_card::qr_path;

/// The standard one's paper and ink.
pub const PAPER: &str = "#EEF2F8"; // printed

/// What the fields become on one person's certificate.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Words {
    pub name: String,
    pub workshop: String,
    pub month: String,
    pub role: String,
    pub team: String,
    pub president: String,
    pub code: String,
}

/// "December 2026" from "2026-12".
pub fn month_words(month: &str) -> String {
    Day::parse(&format!("{month}-01")).map_or_else(String::new, |d| d.month_year(Lang::En))
}

impl Words {
    /// The fields of a text as this person's words; what isn't a field stays.
    pub fn fill(&self, text: &str) -> String {
        let first = crate::shared::names::first_name(&self.name);
        [
            ("{name}", self.name.as_str()),
            ("{first name}", first),
            ("{workshop}", &self.workshop),
            ("{month}", &self.month),
            ("{role}", &self.role),
            ("{team}", &self.team),
            ("{president}", &self.president),
        ]
        .iter()
        .fold(text.to_string(), |s, (field, v)| s.replace(field, v))
    }
}

/// What the page is drawn with.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    /// The address of the uploaded page's picture; none: the standard one's paper.
    pub page: Option<String>,
    pub fonts: Vec<Font>,
    /// The pictures of image zones, by file.
    pub images: HashMap<String, String>,
}

/// A family as the page's style sheet names it: never a family of the app itself.
pub fn css_family(fonts: &[Font], font: &str) -> String {
    let own = match font {
        "plex_sans" => return "\"IBM Plex Sans\", \"IBM Plex Sans Arabic\"".into(),
        "plex_sans_arabic" => return "\"IBM Plex Sans Arabic\", \"IBM Plex Sans\"".into(),
        "plex_mono" => "IBM Plex Mono".into(),
        id => fonts
            .iter()
            .find(|f| f.id == id)
            .map_or_else(|| "IBM Plex Sans".into(), face_name),
    };
    format!("\"{own}\", \"IBM Plex Sans\", \"IBM Plex Sans Arabic\"")
}

/// The name an uploaded font's `@font-face` has.
pub fn face_name(f: &Font) -> String {
    let plain: String = f
        .family
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect();
    format!("Certificate-{plain}")
}

fn colour(c: &str) -> &str {
    let ok = c.len() == 7 && c.starts_with('#') && c.bytes().skip(1).all(|b| b.is_ascii_hexdigit());
    if ok { c } else { "#0B1422" } // printed
}

/// Where a zone is, for its box here and the frame around it in the editor.
pub fn place(z: &Zone) -> String {
    format!(
        "left: calc({} * var(--u)); top: calc({} * var(--u)); width: calc({} * var(--u)); height: calc({} * var(--u));",
        z.x, z.y, z.w, z.h
    )
}

fn side(align: &str) -> &'static str {
    match align {
        "centre" => "center",
        "end" => "right",
        _ => "left",
    }
}

/// How a zone's words are drawn.
fn dress(z: &Zone, fonts: &[Font]) -> String {
    format!(
        "padding: calc({} * var(--u)); font-family: {}; font-weight: {}; font-style: {}; font-size: calc(var(--s, {}) * var(--u)); line-height: {}; letter-spacing: {}em; color: {}; text-align: {};",
        z.inset,
        css_family(fonts, &z.font),
        z.weight,
        if z.italic { "italic" } else { "normal" },
        z.size,
        z.leading / 100.0,
        z.spacing / 100.0,
        colour(&z.colour),
        side(&z.align)
    )
}

fn run_dress(r: &Run, fonts: &[Font]) -> String {
    let mut s = String::new();
    if let Some(f) = &r.font {
        s.push_str(&format!("font-family: {};", css_family(fonts, f)));
    }
    if let Some(n) = r.size {
        s.push_str(&format!("font-size: calc({n} * var(--u));"));
    }
    if let Some(c) = &r.colour {
        s.push_str(&format!("color: {};", colour(c)));
    }
    if let Some(n) = r.spacing {
        s.push_str(&format!("letter-spacing: {}em;", n / 100.0));
    }
    if r.bold {
        s.push_str("font-weight: 700;"); // printed
    }
    if r.italic {
        s.push_str("font-style: italic;");
    }
    if r.underline {
        s.push_str("text-decoration: underline;");
    }
    s
}

/// The QR as squares of ink with nothing behind (R41).
fn qr(code: &str, ink: &str) -> AnyView {
    let link = wameedh_words::certificate::check_link(code);
    let Some((wide, path)) = qr_path(&link) else {
        return ().into_any();
    };
    view! {
        <svg viewBox=format!("0 0 {wide} {wide}") shape-rendering="crispEdges" aria-hidden="true"
            preserveAspectRatio="xMinYMin meet"><path fill=ink.to_string() d=path /></svg>
    }
    .into_any()
}

/// Sets the size a long name is drawn at, and answers how much lower than one line it ends,
/// in points. The same sums as `FIT` in `server/draw/src/sheet.rs`.
fn fit(el: &web_sys::HtmlElement, z: &Zone) -> f64 {
    let Some(words) = el.first_element_child() else {
        return 0.0;
    };
    let style = el.style();
    let point = el.offset_width() as f64 / z.w.max(1.0);
    if point <= 0.0 {
        return 0.0;
    }
    let room = (z.w - 2.0 * z.inset) * point;
    let line = z.leading / 100.0;
    let shrink = z.long == "shrink";
    let ok = |s: f64| {
        let _ = style.set_property("--s", &s.to_string());
        let _ = style.set_property("white-space", if shrink { "nowrap" } else { "normal" });
        let wide = words.get_bounding_client_rect().width();
        let high = words.get_bounding_client_rect().height();
        let fits = wide <= room + 0.5 && f64::from(words.scroll_width()) <= room + 1.0;
        fits && (shrink || high <= (2.0 * line * s + 0.5) * point)
    };
    let low = z.smallest.min(z.size);
    let mut s = z.size;
    if z.long != "two" {
        while s > low && !ok(s) {
            s = (s - 0.5).max(low);
        }
    }
    let _ = style.set_property("--s", &s.to_string());
    let _ = style.set_property("white-space", "normal");
    (words.get_bounding_client_rect().height() / point - line * s).max(0.0)
}

#[component]
fn NameZone(
    z: Zone,
    fonts: Vec<Font>,
    name: String,
    lower: RwSignal<f64>,
    #[prop(into)] fonts_ready: Signal<u32>,
) -> impl IntoView {
    let el = NodeRef::<html::Div>::new();
    let style = format!("{}{}", place(&z), dress(&z, &fonts));
    Effect::new(move |_| {
        fonts_ready.track();
        if let Some(e) = el.get() {
            let z = z.clone();
            // Once it is laid out.
            request_animation_frame(move || {
                let end = fit(&e, &z);
                if (lower.try_get_untracked().unwrap_or(end) - end).abs() > 0.5 {
                    lower.set(end);
                }
            });
        }
    });
    view! { <div class="cert-zone" style=style node_ref=el><span class="cert-name" dir="auto">{name}</span></div> }
}

/// `children` is drawn over the page: the editor's frames.
#[component]
pub fn CertificateSheet(
    #[prop(into)] layout: Signal<Layout>,
    #[prop(into)] look: Signal<Look>,
    #[prop(into)] words: Signal<Words>,
    /// Counts up each time a font has arrived: names are measured again.
    #[prop(optional, into)]
    fonts_ready: Signal<u32>,
    #[prop(into)] label: Signal<String>,
    /// How much a long name pushes what follows it down, for the frames over the page.
    #[prop(optional)]
    lower: Option<RwSignal<f64>>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let lower = lower.unwrap_or_else(|| RwSignal::new(0.0_f64));
    // Without a name, nothing is pushed down.
    Effect::new(move |_| {
        let named = layout.with(|l| l.zones.iter().any(|z| z.kind == "name"));
        if !named && lower.get_untracked() != 0.0 {
            lower.set(0.0);
        }
    });
    let zones = move || {
        let (all, look, w) = (layout.get(), look.get(), words.get());
        all.zones
            .into_iter()
            .map(|z| {
                let style = format!("{}{}", place(&z), dress(&z, &look.fonts));
                match z.kind.as_str() {
                    "name" => {
                        view! {
                            <NameZone z=z fonts=look.fonts.clone() name=w.name.clone() lower=lower fonts_ready=fonts_ready />
                        }
                        .into_any()
                    }
                    "text" => {
                        let follows = z.follows;
                        // Nothing to say, nothing drawn: nobody is president yet.
                        let runs = z
                            .runs
                            .iter()
                            .map(|r| view! { <span style=run_dress(r, &look.fonts)>{w.fill(&r.text)}</span> })
                            .collect_view();
                        view! {
                            <div class="cert-zone" style=style
                                style:margin-top=move || follows.then(|| format!("calc({} * var(--u))", lower.get()))>
                                {runs}
                            </div>
                        }
                        .into_any()
                    }
                    "code" => view! { <div class="cert-zone" style=style>{w.code.clone()}</div> }.into_any(),
                    "qr" => view! {
                        <div class="cert-zone" style=place(&z)>{qr(&w.code, colour(&z.colour))}</div>
                    }
                    .into_any(),
                    "image" => look
                        .images
                        .get(&z.file)
                        .map(|src| view! {
                            <img class="cert-zone cert-image" style=place(&z) src=src.clone() alt="" />
                        })
                        .into_any(),
                    "mark" => view! {
                        <span class="cert-zone cert-mark" style=format!("{}background: {};", place(&z), colour(&z.colour))></span>
                    }
                    .into_any(),
                    "rule" => view! {
                        <span class="cert-zone" style=format!("{}background: {};", place(&z), colour(&z.colour))></span>
                    }
                    .into_any(),
                    _ => ().into_any(),
                }
            })
            .collect_view()
    };
    view! {
        <div class="cert" dir="ltr">
            <div class="cert-page" lang="en" role="img" aria-label=label>
                {move || match look.with(|l| l.page.clone()) {
                    Some(src) => view! { <img class="cert-picture" src=src alt="" /> }.into_any(),
                    None => view! { <span class="cert-paper" style=format!("background: {PAPER};")></span> }.into_any(),
                }}
                {zones}
            </div>
            {children.map(|c| view! { <div class="cert-over">{c()}</div> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fields_become_this_persons_words() {
        let w = Words {
            name: "Sara Meziane".into(),
            workshop: "Embedded Systems".into(),
            month: month_words("2026-12"),
            ..Words::default()
        };
        assert_eq!(
            w.fill("{first name} took part in {workshop}, {month} {x}"),
            "Sara took part in Embedded Systems, December 2026 {x}"
        );
        assert_eq!(month_words("soon"), "");
    }

    #[test]
    fn a_font_is_called_by_its_family() {
        let fonts = [Font {
            id: "7".into(),
            family: "Playfair \"Display".into(),
            ..Font::default()
        }];
        assert!(css_family(&fonts, "7").starts_with("\"Certificate-Playfair--Display\","));
        assert!(css_family(&fonts, "gone").starts_with("\"IBM Plex Sans\""));
        assert_eq!(colour("red;}"), "#0B1422"); // printed
    }
}
