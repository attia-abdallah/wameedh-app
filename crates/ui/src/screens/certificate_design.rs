//! P4.01 Certificate design (113:9895, text zone 119:20557, fonts 119:21084, upload 113:10356,
//! phone 113:11616): the standard certificate, or a page made in other software with the
//! zones placed on it. A click on a zone picks it: its frame moves and resizes it, the panel
//! beside says the rest. A phone only looks at it.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::certificates::{Design, Editor, Font, Layout, Run, Zone};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceMenu, ChoiceOption, ColourField, ColourMenu, IconButton,
    ListCard, ListRow, OwnChoice, RowEnd, Select, SelectOption, StateBlock, TextField, contrast,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificate_sheet::{CertificateSheet, Look, PAPER, Words, month_words, place};
use crate::shared::load::{Load, load_error};

/// The code under the QR while a design is made: no certificate has it.
const SAMPLE_CODE: &str = "W-2026-0000";
const SAMPLE_NAME: &str = "Sara Meziane";

/// A page on its way to the Drive.
#[derive(Debug, Clone, PartialEq)]
pub struct Sending {
    pub name: String,
    pub sent: f64,
    pub total: f64,
}

/// Why a page isn't there.
#[derive(Debug, Clone, PartialEq)]
pub enum Problem {
    /// The file's name (F-415).
    Kind(String),
    /// The file's size (F-413).
    Large(f64),
    /// It arrived, and isn't A4 (F-422).
    NotA4(u32, u32),
    /// F-500.
    Stopped,
    /// Anything else, by its code.
    Other(String),
}

/// What the page holds while it is open.
#[derive(Clone, Copy)]
pub struct Desk {
    pub state: RwSignal<Load<Editor>>,
    /// Our own design, not the standard one: "own" or "standard".
    pub which: RwSignal<String>,
    /// The zones as they are now.
    pub layout: RwSignal<Layout>,
    /// The design's own name, when it is opened by itself (P4.10).
    pub name: RwSignal<String>,
    pub picked: RwSignal<Option<String>>,
    /// The page's picture, once it is read.
    pub page: RwSignal<Option<String>>,
    pub images: RwSignal<HashMap<String, String>>,
    pub fonts_ready: RwSignal<u32>,
    pub sending: RwSignal<Option<Sending>>,
    pub problem: RwSignal<Option<Problem>>,
    pub saving: RwSignal<bool>,
    /// What went wrong with saving, a font or a picture: its code.
    pub failed: RwSignal<Option<String>>,
    /// Another page is asked for, over the one there.
    pub replacing: RwSignal<bool>,
    /// The designs uploaded before, for a workshop to take one: (id, name).
    pub others: RwSignal<Vec<(String, String)>>,
}

impl Desk {
    pub fn new() -> Self {
        Desk {
            state: RwSignal::new(Load::Loading),
            which: RwSignal::new("standard".into()),
            layout: RwSignal::new(Layout::default()),
            name: RwSignal::new(String::new()),
            picked: RwSignal::new(None),
            page: RwSignal::new(None),
            images: RwSignal::new(HashMap::new()),
            fonts_ready: RwSignal::new(0),
            sending: RwSignal::new(None),
            problem: RwSignal::new(None),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            replacing: RwSignal::new(false),
            others: RwSignal::new(Vec::new()),
        }
    }

    /// What was read, on the page.
    pub fn show(&self, e: Editor) {
        self.which.set(
            if e.design.is_some() || e.workshop.is_none() {
                "own"
            } else {
                "standard"
            }
            .into(),
        );
        self.put_back(&e);
        self.state.set(Load::Ready(e));
    }

    /// The zones as they are saved, the name picked.
    fn put_back(&self, e: &Editor) {
        let layout = e
            .design
            .as_ref()
            .map(|d| d.layout.clone())
            .unwrap_or_default();
        self.picked.set(
            layout
                .zones
                .iter()
                .find(|z| z.kind == "name")
                .map(|z| z.id.clone()),
        );
        self.layout.set(layout);
        if let Some(d) = &e.design {
            self.name.set(d.name.clone());
        }
    }

    pub fn editor(&self) -> Option<Editor> {
        self.state.with(|s| match s {
            Load::Ready(e) => Some(e.clone()),
            _ => None,
        })
    }

    pub fn own(&self) -> bool {
        self.which.with(|w| w == "own")
    }

    /// Something to save: other zones, or the other certificate for this workshop.
    pub fn changed(&self) -> bool {
        self.state.with(|s| match s {
            Load::Ready(e) => match (&e.design, self.own()) {
                (Some(d), true) => {
                    self.layout.with(|l| *l != d.layout)
                        || self.name.with(|n| {
                            let n = n.trim();
                            !n.is_empty() && n != d.name
                        })
                }
                (Some(_), false) => e.workshop.is_some(),
                (None, _) => false,
            },
            _ => false,
        })
    }

    pub fn zone(&self) -> Option<Zone> {
        let id = self.picked.get()?;
        self.layout.with(|l| l.zone(&id).cloned())
    }

    /// Changes the picked zone, which stays on the page.
    pub fn change(&self, how: impl FnOnce(&mut Zone)) {
        let Some(id) = self.picked.get_untracked() else {
            return;
        };
        self.layout.update(|l| {
            if let Some(z) = l.zones.iter_mut().find(|z| z.id == id) {
                how(z);
                z.keep_in();
            }
        });
    }

    pub fn add(&self, zone: Zone) {
        let id = zone.id.clone();
        self.layout.update(|l| l.zones.push(zone));
        self.picked.set(Some(id));
    }

    /// Every zone can go (abdallah, 26 Dec), but the last one. Whose certificate it is stays
    /// with the certificate, whatever is printed on it.
    pub fn removable(&self) -> bool {
        self.zone()
            .is_some_and(|z| can_go(&z) && self.layout.with(|l| l.zones.len() > 1))
    }

    pub fn remove(&self) {
        if !untrack(|| self.removable()) {
            return;
        }
        let id = self.picked.get_untracked();
        self.layout
            .update(|l| l.zones.retain(|z| Some(&z.id) != id.as_ref()));
        self.picked.set(self.layout.with_untracked(|l| {
            l.zones
                .iter()
                .find(|z| z.kind == "name")
                .map(|z| z.id.clone())
        }));
    }
}

/// A text to write, in the name's colour.
pub fn new_text(lang: Lang, l: &Layout) -> Zone {
    Zone {
        id: l.new_id("text"),
        colour: l
            .zones
            .iter()
            .find(|z| z.kind == "name")
            .map_or_else(|| "#0B1422".into(), |z| z.colour.clone()), // printed
        x: 60.0,
        y: 396.0,
        w: 300.0,
        h: 40.0,
        runs: vec![Run {
            text: t(lang, "cd-new-text", None),
            ..Run::default()
        }],
        ..Zone::default()
    }
}

/// The mark and the line of the club's own page stay.
fn can_go(z: &Zone) -> bool {
    !matches!(z.kind.as_str(), "mark" | "rule")
}

/// What the page asks for.
#[derive(Clone, Copy)]
pub struct Acts {
    /// A file for the page: a new design, or in place of the one there.
    pub send: Callback<web_sys::File>,
    pub stop: Callback<()>,
    /// The page that isn't A4, whole inside it.
    pub fit: Callback<()>,
    /// The upload that stopped, once more.
    pub again: Callback<()>,
    /// "Place the name and QR".
    pub place: Callback<()>,
    pub font: Callback<web_sys::File>,
    /// A picture for a new image zone.
    pub image: Callback<web_sys::File>,
    pub save: Callback<()>,
    /// A design uploaded before, for this workshop.
    pub choose: Callback<String>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

pub fn said(lang: Lang, key: &str, args: &[(&'static str, String)]) -> String {
    let mut a = FluentArgs::new();
    for (k, v) in args {
        a.set(*k, v.clone());
    }
    t(lang, key, Some(&a))
}

/// "2.4 MB", or "80 KB" for a small one.
pub fn size_words(lang: Lang, bytes: f64) -> String {
    let (key, n) = if bytes < 100_000.0 {
        ("cd-kb", format!("{:.0}", (bytes / 1000.0).max(1.0)))
    } else {
        ("cd-mb", format!("{:.1}", bytes / 1_000_000.0))
    };
    let n = if lang == Lang::Fr {
        n.replace('.', ",")
    } else {
        n
    };
    said(lang, key, &[("n", n)])
}

/// What a zone is called in the list and over the page.
fn zone_name(lang: Lang, z: &Zone) -> String {
    match z.kind.as_str() {
        "name" => t(lang, "cd-name", None),
        "qr" => "QR".into(),
        "code" => t(lang, "cd-code", None),
        "image" => t(lang, "cd-image", None),
        "mark" => t(lang, "cd-mark", None),
        "rule" => t(lang, "cd-rule", None),
        _ => {
            let text = z.text();
            if text == "{president}" {
                return t(lang, "cd-field-president", None);
            }
            if text.contains("{workshop}") {
                t(lang, "cd-workshop-line", None)
            } else if text.trim().is_empty() {
                t(lang, "cd-text", None)
            } else {
                text
            }
        }
    }
}

/// The family of a font, as the box and the toolbar say it.
fn font_words(fonts: &[Font], font: &str) -> String {
    match font {
        "plex_sans_arabic" => "IBM Plex Sans Arabic".into(),
        "plex_mono" => "IBM Plex Mono".into(),
        id => fonts
            .iter()
            .find(|f| f.id == id)
            .map_or_else(|| "IBM Plex Sans".into(), |f| f.family.clone()),
    }
}

/// "SemiBold", in any language: fonts name their styles so.
fn style_words(weight: u16, italic: bool) -> String {
    let w = match weight {
        ..=149 => "Thin",
        150..=249 => "ExtraLight",
        250..=349 => "Light",
        350..=449 => "Regular",
        450..=549 => "Medium",
        550..=649 => "SemiBold",
        650..=749 => "Bold",
        750..=849 => "ExtraBold",
        _ => "Black",
    };
    match (w, italic) {
        ("Regular", true) => "Italic".into(),
        (w, true) => format!("{w} Italic"),
        (w, false) => w.into(),
    }
}

/// The families to pick from, each with where it is from: (a font's id, words).
fn families(lang: Lang, fonts: &[Font]) -> Vec<(String, String)> {
    let bundled = t(lang, "cd-bundled", None);
    let mut all: Vec<(String, String)> = [
        ("plex_sans", "IBM Plex Sans"),
        ("plex_sans_arabic", "IBM Plex Sans Arabic"),
        ("plex_mono", "IBM Plex Mono"),
    ]
    .iter()
    .map(|(id, name)| (id.to_string(), format!("{name}\n{bundled}")))
    .collect();
    let mut seen: Vec<&str> = Vec::new();
    for f in fonts {
        if seen.contains(&f.family.as_str()) {
            continue;
        }
        seen.push(&f.family);
        let styles = fonts.iter().filter(|o| o.family == f.family).count();
        let mut a = FluentArgs::new();
        a.set("n", styles as u32);
        a.set("by", f.by.clone().unwrap_or_default());
        let key = if f.by.is_some() {
            "cd-font-by"
        } else {
            "cd-font-styles"
        };
        all.push((
            main_style(fonts, &f.family),
            format!("{}\n{}", f.family, t(lang, key, Some(&a))),
        ));
    }
    all
}

/// The style a family starts with: upright, and nearest to regular.
fn main_style(fonts: &[Font], family: &str) -> String {
    fonts
        .iter()
        .filter(|f| f.family == family)
        .min_by_key(|f| (f.italic, f.weight.abs_diff(400)))
        .map(|f| f.id.clone())
        .unwrap_or_default()
}

/// The weights a font can be drawn in, upright and leaning.
fn styles(fonts: &[Font], font: &str) -> Vec<(u16, bool)> {
    match font {
        "plex_sans" => vec![
            (400, false),
            (500, false),
            (600, false),
            (400, true),
            (500, true),
            (600, true),
        ],
        "plex_sans_arabic" => vec![(400, false), (500, false), (600, false)],
        "plex_mono" => vec![(400, false), (500, false)],
        id => {
            let family = fonts.iter().find(|f| f.id == id).map(|f| f.family.clone());
            fonts
                .iter()
                .filter(|f| Some(&f.family) == family.as_ref())
                .map(|f| (f.weight, f.italic))
                .collect()
        }
    }
}

/// A number typed or picked: "110%", "1,5".
pub fn number(typed: &str, low: f64, high: f64) -> Option<f64> {
    let plain = typed
        .trim()
        .trim_end_matches('%')
        .trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()?;
    (low..=high)
        .contains(&plain)
        .then(|| (plain * 10.0).round() / 10.0)
}

/// A box whose value is one of the usual ones or a typed one.
#[component]
fn Pick(
    label: &'static str,
    #[prop(into)] now: Signal<String>,
    #[prop(into)] usual: Signal<Vec<String>>,
    /// What the search field asks for.
    ask: &'static str,
    /// What is typed as a value to offer; none when it can't be one.
    read: Callback<String, Option<String>>,
    set: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let value = RwSignal::new(now.get_untracked());
    Effect::new(move |_| {
        let n = now.get();
        if value.get_untracked() != n {
            value.set(n);
        }
    });
    Effect::new(move |_| {
        let v = value.get();
        if v != now.get_untracked() {
            set.run(v);
        }
    });
    let options = Signal::derive(move || {
        let mut all = usual.get();
        let n = now.get();
        if !all.contains(&n) {
            all.insert(0, n);
        }
        all.into_iter()
            .map(|v| SelectOption {
                // "#F4F4EF" keeps its # in front in Arabic.
                label: format!("\u{2066}{v}\u{2069}"),
                value: v,
            })
            .collect::<Vec<_>>()
    });
    let own = own_choice(options, read, Callback::new(move |v| value.set(v)));
    view! { <Select label=tr(label) options=options value=value search=tr(ask) own=own /> }
}

fn own_choice(
    options: Signal<Vec<SelectOption>>,
    read: Callback<String, Option<String>>,
    set: Callback<String>,
) -> OwnChoice {
    OwnChoice {
        offer: Callback::new(move |typed: String| {
            read.run(typed)
                .filter(|v| !options.with_untracked(|o| o.iter().any(|o| o.value == *v)))
        }),
        add: Callback::new(move |typed: String| {
            if let Some(v) = read.run(typed) {
                set.run(v);
            }
        }),
    }
}

fn list(values: &[f64], end: &str) -> Vec<String> {
    values.iter().map(|v| format!("{v}{end}")).collect()
}

const SIZES: [f64; 12] = [
    10.0, 12.0, 14.0, 16.0, 18.0, 20.0, 24.0, 32.0, 40.0, 44.0, 48.0, 64.0,
];

fn read_size() -> Callback<String, Option<String>> {
    Callback::new(|s: String| number(&s, 4.0, 200.0).map(|n| n.to_string()))
}
fn read_percent(low: f64, high: f64) -> Callback<String, Option<String>> {
    Callback::new(move |s: String| number(&s, low, high).map(|n| format!("{n}%")))
}
/// The colours on this design, the zones' and their words'.
fn colours(l: &Layout) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for c in l.zones.iter().flat_map(|z| {
        std::iter::once(&z.colour).chain(z.runs.iter().filter_map(|r| r.colour.as_ref()))
    }) {
        if !all.contains(c) {
            all.push(c.clone());
        }
    }
    all
}

/// What the picker offers first: the zones' colours, then the page's own (1459:106689).
fn colours_used(desk: Desk, standard: Signal<bool>) -> Signal<Vec<String>> {
    let on_page = RwSignal::new(Vec::<String>::new());
    let page = Memo::new(move |_| desk.page.get().filter(|_| !standard.get()));
    Effect::new(move |_| {
        on_page.set(Vec::new());
        let Some(url) = page.get() else { return };
        leptos::task::spawn_local(async move {
            let got = page_pixels(&url, None).await.unwrap_or_default();
            if page.try_get_untracked().flatten() == Some(url) {
                let _ = on_page.try_set(main_colours(&got));
            }
        });
    });
    Signal::derive(move || {
        let mut all = desk.layout.with(colours);
        for c in on_page.get() {
            if !all.iter().any(|a| near(a, &c)) {
                all.push(c);
            }
        }
        all
    })
}

fn levels(c: &str) -> Option<[i32; 3]> {
    let n = i32::from_str_radix(c.strip_prefix('#')?, 16).ok()?;
    Some([n >> 16, (n >> 8) & 255, n & 255])
}

/// Too alike to be offered twice.
fn near(a: &str, b: &str) -> bool {
    match (levels(a), levels(b)) {
        (Some(a), Some(b)) => a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum::<i32>() < 48,
        _ => a == b,
    }
}

/// The colours that fill a page (its pixels, red, green, blue and see-through), the widest
/// first, five at most: a soft edge or a photo's thousand shades aren't among them.
fn main_colours(data: &[u8]) -> Vec<String> {
    let mut found: std::collections::HashMap<[u8; 3], (u32, [u32; 3])> = Default::default();
    for p in data.as_chunks::<4>().0.iter().filter(|p| p[3] > 200) {
        let one = found.entry([p[0] / 16, p[1] / 16, p[2] / 16]).or_default();
        one.0 += 1;
        for i in 0..3 {
            one.1[i] += u32::from(p[i]);
        }
    }
    let least = (data.len() / 4 / 100).max(1) as u32;
    let mut all: Vec<_> = found
        .into_iter()
        .filter(|(_, (n, _))| *n >= least)
        .collect();
    all.sort_by_key(|(k, (n, _))| (std::cmp::Reverse(*n), *k));
    let mut out: Vec<String> = Vec::new();
    for (_, (n, [r, g, b])) in all {
        let c = format!("#{:02X}{:02X}{:02X}", r / n, g / n, b / n);
        if out.len() < 5 && !out.iter().any(|o| near(o, &c)) {
            out.push(c);
        }
    }
    out
}

/// Which way each handle pulls: (left, top, right, bottom).
const HANDLES: [(&str, bool, bool, bool, bool); 8] = [
    ("nw", true, true, false, false),
    ("n", false, true, false, false),
    ("ne", false, true, true, false),
    ("w", true, false, false, false),
    ("e", false, false, true, false),
    ("sw", true, false, false, true),
    ("s", false, false, false, true),
    ("se", false, false, true, true),
];

#[derive(Clone)]
struct Pull {
    from: (f64, f64),
    was: Zone,
    /// The width of a point, in pixels.
    point: f64,
    /// None: the whole zone moves.
    side: Option<(bool, bool, bool, bool)>,
}

/// The zone after its frame was pulled that far, in points.
fn pulled(was: &Zone, side: Option<(bool, bool, bool, bool)>, dx: f64, dy: f64) -> Zone {
    let mut z = was.clone();
    match side {
        None => {
            z.x += dx;
            z.y += dy;
        }
        Some((left, top, right, bottom)) => {
            if left {
                let dx = dx.clamp(-was.x, was.w - 8.0);
                z.x += dx;
                z.w -= dx;
            }
            if top {
                let dy = dy.clamp(-was.y, was.h - 8.0);
                z.y += dy;
                z.h -= dy;
            }
            if right {
                z.w = (was.w + dx).min(wameedh_supa::certificates::WIDE - was.x);
            }
            if bottom {
                z.h = (was.h + dy).min(wameedh_supa::certificates::HIGH - was.y);
            }
            // A QR stays square.
            if z.kind == "qr" {
                let s = if left || right { z.w } else { z.h };
                if left {
                    z.x = was.x + was.w - s;
                }
                if top {
                    z.y = was.y + was.h - s;
                }
                (z.w, z.h) = (s, s);
            }
        }
    }
    z.keep_in();
    z
}

/// The words picked in the text field, in characters.
#[derive(Clone, Copy, PartialEq, Default)]
pub struct Picked(usize, usize);

/// The frames over the page: each zone's, the picked one's handles, and over a text the bar
/// that styles its words.
#[component]
pub fn Frames(
    desk: Desk,
    words: RwSignal<Picked>,
    fonts: Signal<Vec<Font>>,
    /// One person's page (P4.03, P4.09): only the picked zone's frame shows, and unnamed.
    #[prop(optional)]
    quiet: bool,
    /// Only the zone of this kind can be moved.
    #[prop(optional)]
    only: Option<&'static str>,
    /// Whether the bar over a text shows; without it, always.
    #[prop(optional, into)]
    bar: Option<Signal<bool>>,
    /// What `CertificateSheet` says of the zones that follow a long name.
    #[prop(optional)]
    lower: Option<RwSignal<f64>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let pull = StoredValue::new(None::<Pull>);
    let start = move |ev: &web_sys::PointerEvent, id: &str, side| {
        if ev.button() != 0 {
            return;
        }
        let Some(was) = desk.layout.with_untracked(|l| l.zone(id).cloned()) else {
            return;
        };
        let wide = ev
            .current_target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| {
                let _ = e.set_pointer_capture(ev.pointer_id());
                e.closest(".cert").ok().flatten()
            })
            .map_or(0.0, |e| e.get_bounding_client_rect().width());
        if wide <= 0.0 {
            return;
        }
        pull.set_value(Some(Pull {
            from: (f64::from(ev.client_x()), f64::from(ev.client_y())),
            was,
            point: wide / wameedh_supa::certificates::WIDE,
            side,
        }));
    };
    let on_move = move |ev: web_sys::PointerEvent| {
        let Some(p) = pull.get_value() else { return };
        let dx = (f64::from(ev.client_x()) - p.from.0) / p.point;
        let dy = (f64::from(ev.client_y()) - p.from.1) / p.point;
        // A click isn't a move.
        if p.side.is_none() && dx.hypot(dy) < 3.0 {
            return;
        }
        let z = pulled(&p.was, p.side, dx, dy);
        desk.change(|now| (now.x, now.y, now.w, now.h) = (z.x, z.y, z.w, z.h));
    };
    let stop = move |_| pull.set_value(None);
    let on_key = move |ev: web_sys::KeyboardEvent| {
        let by = if ev.shift_key() { 10.0 } else { 1.0 };
        let (dx, dy) = match ev.key().as_str() {
            "ArrowLeft" => (-by, 0.0),
            "ArrowRight" => (by, 0.0),
            "ArrowUp" => (0.0, -by),
            "ArrowDown" => (0.0, by),
            "Delete" | "Backspace" if only.is_none() => {
                ev.prevent_default();
                desk.remove();
                return;
            }
            _ => return,
        };
        ev.prevent_default();
        desk.change(|z| *z = pulled(z, None, dx, dy));
    };
    let ids = Memo::new(move |_| {
        desk.layout.with(|l| {
            l.zones
                .iter()
                .filter(|z| only.is_none_or(|k| z.kind == k))
                .map(|z| (z.id.clone(), z.kind.clone()))
                .collect::<Vec<_>>()
        })
    });
    let frame = move |(id, kind): (String, String)| {
        let zone = {
            let id = id.clone();
            Signal::derive(move || {
                desk.layout
                    .with(|l| l.zone(&id).cloned())
                    .unwrap_or_default()
            })
        };
        let on = {
            let id = id.clone();
            Memo::new(move |_| desk.picked.with(|p| p.as_ref() == Some(&id)))
        };
        let name = move || zone_name(ui.lang.get(), &zone.get());
        let is_name = kind == "name";
        let is_text = kind == "text";
        // QR and Code are named above them, the workshop's line beside it.
        let above = kind == "qr" || kind == "code";
        let two = move || is_name && !quiet && zone.with(|z| z.long != "shrink");
        let half = move || {
            zone.with(|z| format!("calc({} * var(--u))", z.inset + z.size * z.leading / 100.0))
        };
        let (id1, id2, id3) = (id.clone(), id.clone(), id.clone());
        view! {
            <div class="cd-frame" class:cd-on=move || on.get() class:cd-text-on=move || is_text && on.get()
                class:cd-quietly=quiet style=move || zone.with(place)
                style:margin-top=move || lower.filter(|_| zone.with(|z| z.follows)).map(|l| format!("calc({} * var(--u))", l.get()))>
                <button type="button" class="cd-grab" aria-label=name aria-pressed=move || if on.get() { "true" } else { "false" }
                    on:pointerdown=move |ev| {
                        desk.picked.set(Some(id1.clone()));
                        start(&ev, &id1, None);
                    }
                    on:pointermove=on_move on:pointerup=stop on:pointercancel=stop
                    on:focus=move |_| if desk.picked.with_untracked(|p| p.as_ref() != Some(&id2)) {
                        desk.picked.set(Some(id2.clone()));
                    }
                    on:keydown=on_key></button>
                {move || (is_name && !quiet && on.get()).then(|| view! {
                    <span class="cd-label cd-beside t-caption">{t(ui.lang.get(), "cd-line-1", None)}</span>
                    {two().then(|| view! {
                        <span class="cd-second" style:top=half></span>
                        <span class="cd-label cd-beside t-caption" style:top=half>{t(ui.lang.get(), "cd-line-2", None)}</span>
                    })}
                })}
                {(!is_name && !quiet).then(|| view! {
                    <span class="cd-label t-caption" class:cd-above=above class:cd-beside=!above>{name}</span>
                })}
                {move || on.get().then(|| {
                    let id = id3.clone();
                    HANDLES.map(|(name, l, t, r, b)| {
                        let id = id.clone();
                        view! {
                            <span class=format!("cd-handle cd-{name}")
                                on:pointerdown=move |ev| start(&ev, &id, Some((l, t, r, b)))
                                on:pointermove=on_move on:pointerup=stop on:pointercancel=stop></span>
                        }
                    }).collect_view()
                })}
                {move || (is_text && on.get() && bar.is_none_or(|b| b.get())).then(|| view! { <Bar desk=desk words=words fonts=fonts /> })}
            </div>
        }
    };
    view! { <For each=move || ids.get() key=|k| k.clone() let:k>{frame(k)}</For> }
}

/// Font, size, bold, italic, underline, spacing and colour of the words picked in the text
/// field, or of the whole text.
#[component]
fn Bar(desk: Desk, words: RwSignal<Picked>, fonts: Signal<Vec<Font>>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let used = colours_used(desk, Signal::stored(false));
    let zone = Memo::new(move |_| desk.zone().unwrap_or_default());
    let run = Memo::new(move |_| zone.with(|z| z.look_at(words.get().0)));
    let style = move |change: Box<dyn Fn(&mut Run)>| {
        let p = words.get_untracked();
        desk.change(|z| z.restyle(p.0, p.1, change));
    };
    let font = Signal::derive(move || {
        run.with(|r| r.font.clone())
            .unwrap_or_else(|| zone.with(|z| z.font.clone()))
    });
    let size = Signal::derive(move || {
        run.with(|r| r.size)
            .unwrap_or_else(|| zone.with(|z| z.size))
    });
    let spacing = Signal::derive(move || {
        run.with(|r| r.spacing)
            .unwrap_or_else(|| zone.with(|z| z.spacing))
    });
    let colour = Signal::derive(move || {
        run.with(|r| r.colour.clone())
            .unwrap_or_else(|| zone.with(|z| z.colour.clone()))
    });
    let colour_open = RwSignal::new(false);
    // The words stay picked in the field while the bar is used.
    let hold = |ev: web_sys::MouseEvent| {
        let field = ev
            .target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|e| e.tag_name() == "INPUT");
        if !field {
            ev.prevent_default();
        }
    };
    let menu = move |label: Signal<String>,
                     title: &'static str,
                     options: Signal<Vec<SelectOption>>,
                     now: Signal<String>,
                     own: Option<(&'static str, Callback<String, Option<String>>)>,
                     set: Callback<String>| {
        let open = RwSignal::new(false);
        let value = RwSignal::new(now.get_untracked());
        Effect::new(move |_| value.set(now.get()));
        Effect::new(move |_| {
            let v = value.get();
            if v != now.get_untracked() {
                set.run(v);
            }
        });
        let pairs = Signal::derive(move || {
            options
                .get()
                .into_iter()
                .map(|o| (o.value, o.label))
                .collect::<Vec<_>>()
        });
        view! {
            <span class="menu-anchor">
                <button type="button" class="cd-tool t-label" aria-haspopup="listbox" aria-label=move || tr(title).get()
                    aria-expanded=move || if open.get() { "true" } else { "false" }
                    on:click=move |_| open.update(|o| *o = !*o)>{label}</button>
                {match own {
                    Some((ask, read)) => {
                        let own = own_choice(options, read, Callback::new(move |v| { value.set(v); open.set(false); }));
                        view! {
                            <ChoiceMenu title=tr(title) options=pairs value=value open=open phone=false
                                search=tr(ask) still=true own=Some(own) />
                        }.into_any()
                    }
                    None => view! {
                        <ChoiceMenu title=tr(title) options=pairs value=value open=open phone=false />
                    }.into_any(),
                }}
            </span>
        }
    };
    let options = |all: Vec<String>, now: String| {
        let mut all = all;
        if !all.contains(&now) {
            all.insert(0, now);
        }
        all.into_iter()
            .map(|v| SelectOption {
                label: v.clone(),
                value: v,
            })
            .collect::<Vec<_>>()
    };
    let toggle = move |key: &'static str,
                       letter: &'static str,
                       class: &'static str,
                       on: fn(&Run) -> bool,
                       set: fn(&mut Run, bool)| {
        let is_on = move || run.with(on);
        view! {
            <button type="button" class=format!("cd-tool cd-letter {class}") class:cd-tool-on=is_on
                aria-label=move || t(ui.lang.get(), key, None) title=move || t(ui.lang.get(), key, None)
                aria-pressed=move || if is_on() { "true" } else { "false" }
                on:click=move |_| {
                    let to = !run.with_untracked(on);
                    style(Box::new(move |r| set(r, to)));
                }>{letter}</button>
        }
    };
    let percent = move || format!("{}%", spacing.get());
    view! {
        <div class="cd-bar" role="toolbar" aria-label=move || t(ui.lang.get(), "cd-style", None) on:mousedown=hold>
            {menu(
                Signal::derive(move || fonts.with(|f| font_words(f, &font.get())).replace("IBM ", "")),
                "cd-font",
                Signal::derive(move || fonts.with(|f| families(ui.lang.get(), f)).into_iter()
                    .map(|(value, label)| SelectOption { value, label }).collect()),
                font,
                None,
                Callback::new(move |v: String| style(Box::new(move |r| r.font = Some(v.clone())))),
            )}
            {menu(
                Signal::derive(move || size.get().to_string()),
                "cd-size",
                Signal::derive(move || options(list(&SIZES, ""), size.get().to_string())),
                Signal::derive(move || size.get().to_string()),
                Some(("cd-type-size", read_size())),
                Callback::new(move |v: String| if let Some(n) = number(&v, 4.0, 200.0) {
                    style(Box::new(move |r| r.size = Some(n)));
                }),
            )}
            {toggle("cd-bold", "B", "cd-bold", |r| r.bold, |r, on| r.bold = on)}
            {toggle("cd-italic", "I", "cd-italic", |r| r.italic, |r, on| r.italic = on)}
            {toggle("cd-underline", "U", "cd-underline", |r| r.underline, |r, on| r.underline = on)}
            {menu(
                tr("cd-spacing-short"),
                "cd-spacing",
                Signal::derive(move || options(list(&[0.0, 2.0, 4.0, 6.0, 10.0, 20.0], "%"), percent())),
                Signal::derive(percent),
                Some(("cd-type-percent", read_percent(-10.0, 50.0))),
                Callback::new(move |v: String| if let Some(n) = number(&v, -10.0, 50.0) {
                    style(Box::new(move |r| r.spacing = Some(n)));
                }),
            )}
            <span class="menu-anchor">
                <button type="button" class="cd-tool t-label" aria-haspopup="dialog"
                    aria-expanded=move || if colour_open.get() { "true" } else { "false" }
                    on:click=move |_| colour_open.update(|o| *o = !*o)>{tr("cd-colour")}</button>
                <ColourMenu open=colour_open now=colour used=used typed=true phone=false
                    set=Callback::new(move |v: String| style(Box::new(move |r| r.colour = Some(v.clone())))) />
            </span>
        </div>
    }
}

/// Start, Centre, End.
#[component]
pub fn Align(desk: Desk) -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <Boxes label=Signal::derive(move || t(ui.lang.get(), "cd-align", None)) hidden_label=true
            options=vec![("start", "cd-start"), ("centre", "cd-centre"), ("end", "cd-end")]
            now=Signal::derive(move || desk.zone().map(|z| z.align).unwrap_or_default())
            set=Callback::new(move |v: String| desk.change(|z| z.align = v)) />
    }
}

/// Answers side by side, one of them chosen.
#[component]
fn Boxes(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] hidden_label: bool,
    options: Vec<(&'static str, &'static str)>,
    #[prop(into)] now: Signal<String>,
    set: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let value = RwSignal::new(now.get_untracked());
    Effect::new(move |_| {
        let n = now.get();
        if value.get_untracked() != n {
            value.set(n);
        }
    });
    Effect::new(move |_| {
        let v = value.get();
        if v != now.get_untracked() {
            set.run(v);
        }
    });
    let shown = Signal::derive(move || {
        options
            .iter()
            .map(|(v, k)| ChoiceOption {
                value: v.to_string(),
                label: t(ui.lang.get(), k, None),
            })
            .collect::<Vec<_>>()
    });
    view! {
        <div class="cd-boxes" class:cd-no-label=hidden_label>
            <ChoiceGroup label=label options=shown value=value />
        </div>
    }
}

/// The font of the picked zone, with its style, and the way to upload another.
#[component]
fn FontPick(desk: Desk, fonts: Signal<Vec<Font>>, on_font: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let zone = Memo::new(move |_| desk.zone().unwrap_or_default());
    let value = RwSignal::new(String::new());
    Effect::new(move |_| {
        value.set(zone.with(|z| {
            fonts.with(|f| {
                let family = f.iter().find(|o| o.id == z.font).map(|o| o.family.clone());
                family.map_or_else(|| z.font.clone(), |n| main_style(f, &n))
            })
        }))
    });
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut all: Vec<SelectOption> = fonts
            .with(|f| families(lang, f))
            .into_iter()
            .map(|(value, label)| SelectOption { value, label })
            .collect();
        all.push(SelectOption {
            value: "upload".into(),
            label: format!(
                "{}\n{}",
                t(lang, "cd-upload-font", None),
                t(lang, "cd-upload-font-line", None)
            ),
        });
        all
    });
    let shown = Signal::derive(move || {
        Some(zone.with(|z| {
            let name = fonts.with(|f| font_words(f, &z.font));
            // With several styles, Style under it says which one.
            if fonts.with(|f| styles(f, &z.font).len() > 1) {
                name
            } else {
                format!("{name} {}", style_words(z.weight, z.italic))
            }
        }))
    });
    let pick = Callback::new(move |v: String| {
        if v == "upload" {
            on_font.run(());
            return;
        }
        let ways = fonts.with_untracked(|f| styles(f, &v));
        desk.change(|z| {
            // As heavy as before, when the font has it.
            let (weight, italic) = ways
                .iter()
                .min_by_key(|(w, i)| (*i != z.italic, w.abs_diff(z.weight)))
                .copied()
                .unwrap_or((400, false));
            (z.font, z.weight, z.italic) = (v, weight, italic);
        });
    });
    let ways = Memo::new(move |_| zone.with(|z| fonts.with(|f| styles(f, &z.font))));
    let style_options = Signal::derive(move || {
        ways.get()
            .into_iter()
            .map(|(w, i)| style_words(w, i))
            .map(|s| SelectOption {
                value: s.clone(),
                label: s,
            })
            .collect::<Vec<_>>()
    });
    let style_now = RwSignal::new(String::new());
    Effect::new(move |_| style_now.set(zone.with(|z| style_words(z.weight, z.italic))));
    let pick_style = Callback::new(move |v: String| {
        if let Some((w, i)) = ways
            .get_untracked()
            .into_iter()
            .find(|(w, i)| style_words(*w, *i) == v)
        {
            desk.change(|z| (z.weight, z.italic) = (w, i));
        }
    });
    view! {
        <Select label=tr("cd-font") options=options value=value shown=shown on_pick=pick />
        <Show when=move || ways.with(|w| w.len() > 1)>
            <Select label=tr("cd-font-style") options=style_options value=style_now on_pick=pick_style />
        </Show>
        <div class="cd-quiet"><Button label=tr("cd-upload-font") kind=ButtonKind::Quiet on_click=on_font /></div>
    }
}

/// The size a zone's words start with, and their colour.
fn first_look(z: &Zone) -> (f64, String) {
    let first = z.look_at(0);
    (
        first.size.unwrap_or(z.size),
        first.colour.unwrap_or_else(|| z.colour.clone()),
    )
}

pub fn resize(z: &mut Zone, size: f64) {
    z.size = size;
    z.runs.iter_mut().for_each(|r| r.size = None);
}

pub fn size_pick(desk: Desk) -> impl IntoView {
    view! {
        <Pick label="cd-size" now=Signal::derive(move || desk.zone().map(|z| first_look(&z).0.to_string()).unwrap_or_default())
            usual=Signal::stored(list(&SIZES, "")) ask="cd-type-size" read=read_size()
            set=Callback::new(move |v: String| if let Some(n) = number(&v, 4.0, 200.0) {
                desk.change(|z| resize(z, n));
            }) />
    }
}

/// Of the whole zone, a text's words included.
#[component]
pub fn SizeAndColour(desk: Desk, #[prop(optional)] phone: bool) -> impl IntoView {
    view! {
        <div class="cd-two">
            {size_pick(desk)}
            <ColourPick desk=desk phone=phone />
        </div>
    }
}

/// Under this, a phone may not tell the QR from the page.
const SCANS: f64 = 3.0;

#[component]
pub fn ColourPick(
    desk: Desk,
    #[prop(optional)] phone: bool,
    /// The club's own page is under the zones, not an uploaded one.
    #[prop(optional, into)]
    standard: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let now = Memo::new(move |_| desk.zone().map(|z| first_look(&z).1).unwrap_or_default());
    let used = colours_used(desk, standard);
    // The page behind the QR, once it stops moving.
    let behind = RwSignal::new(None::<String>);
    let spot = Memo::new(move |_| {
        let z = desk.zone().filter(|z| z.kind == "qr")?;
        let page = if standard.get() {
            None
        } else {
            Some(desk.page.get()?)
        };
        Some((page, z.x, z.y, z.w, z.h))
    });
    Effect::new(move |_| {
        let Some((page, x, y, w, h)) = spot.get() else {
            behind.set(None);
            return;
        };
        let Some(page) = page else {
            behind.set(Some(PAPER.into()));
            return;
        };
        leptos::task::spawn_local(async move {
            let got = page_colour(&page, (x, y, w, h)).await;
            let same = spot
                .try_get_untracked()
                .flatten()
                .is_some_and(|s| s == (Some(page), x, y, w, h));
            if same {
                let _ = behind.try_set(got);
            }
        });
    });
    let warning = Signal::derive(move || {
        let near = contrast(&now.get(), &behind.get()?)? < SCANS;
        near.then(|| t(ui.lang.get(), "cd-qr-near", None))
    });
    view! {
        <ColourField now=now used=used warning=warning phone=phone
            set=Callback::new(move |v: String| desk.change(|z| {
                z.runs.iter_mut().for_each(|r| r.colour = None);
                z.colour = v;
            })) />
    }
}

/// A page's pixels, a quarter as wide as its points: all of it, or one place (points).
async fn page_pixels(url: &str, place: Option<(f64, f64, f64, f64)>) -> Option<Vec<u8>> {
    use wameedh_supa::certificates::{HIGH, WIDE};
    let img = web_sys::HtmlImageElement::new().ok()?;
    img.set_src(url);
    wasm_bindgen_futures::JsFuture::from(img.decode())
        .await
        .ok()?;
    let canvas: web_sys::HtmlCanvasElement =
        document().create_element("canvas").ok()?.dyn_into().ok()?;
    let (wide, high) = (WIDE / 4.0, HIGH / 4.0);
    canvas.set_width(wide as u32);
    canvas.set_height(high as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_image_element_and_dw_and_dh(&img, 0.0, 0.0, wide, high)
        .ok()?;
    let (x, y, w, h) = place.unwrap_or((0.0, 0.0, WIDE, HIGH));
    let data = ctx
        .get_image_data(x / 4.0, y / 4.0, (w / 4.0).max(1.0), (h / 4.0).max(1.0))
        .ok()?
        .data();
    Some(data.0)
}

/// The colour of a page in that place (points), all of it mixed.
pub async fn page_colour(url: &str, place: (f64, f64, f64, f64)) -> Option<String> {
    let data = page_pixels(url, Some(place)).await?;
    let n = (data.len() as u64 / 4).max(1);
    let one = |i: usize| {
        data.iter()
            .skip(i)
            .step_by(4)
            .map(|p| u64::from(*p))
            .sum::<u64>()
            / n
    };
    // A drawing without a page of its own is on white paper.
    Some(match one(3) {
        0 => "#FFFFFF".into(), // printed
        _ => format!("#{:02X}{:02X}{:02X}", one(0), one(1), one(2)),
    })
}

/// What was removed can come back, where the design had it; and with neither the QR nor the
/// code, one line says what that means.
#[component]
pub fn AddBack(
    desk: Desk,
    /// The zones as they were: the design's, or as saved.
    was: Signal<Layout>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let gone = Memo::new(move |_| {
        desk.layout.with(|l| {
            ["name", "qr", "code"]
                .into_iter()
                .filter(|k| !l.zones.iter().any(|z| z.kind == *k))
                .collect::<Vec<_>>()
        })
    });
    let unchecked = move || {
        gone.with(|g| g.contains(&"qr") && g.contains(&"code"))
            .then(|| view! { <p class="cd-hint t-caption">{t(ui.lang.get(), "cd-no-check", None)}</p> })
    };
    let buttons = move || {
        gone.get()
            .into_iter()
            .map(|kind| {
                let key = match kind {
                    "name" => "cd-add-name",
                    "qr" => "cd-add-qr",
                    _ => "cd-add-code",
                };
                view! {
                    <Button label=Signal::derive(move || t(ui.lang.get(), key, None)) kind=ButtonKind::Quiet
                        on_click=Callback::new(move |()| {
                            if let Some(z) = desk.layout.with_untracked(|l| was.with_untracked(|w| zone_back(kind, w, l))) {
                                desk.add(z);
                            }
                        }) />
                }
            })
            .collect_view()
    };
    view! {
        {unchecked}
        {move || (!gone.with(Vec::is_empty)).then(|| view! { <div class="cd-quiet">{buttons()}</div> })}
    }
}

/// The name, the QR or the code again: as the design had it, else in its usual place, in the
/// ink of what is still there.
fn zone_back(kind: &str, was: &Layout, now: &Layout) -> Option<Zone> {
    let find = |l: &Layout| l.zones.iter().find(|z| z.kind == kind).cloned();
    let mut z = find(was).or_else(|| {
        let mut z = find(&Layout::first(false))?;
        if let Some(other) = now
            .zones
            .iter()
            .find(|z| !z.colour.is_empty() && z.kind != "image")
        {
            z.colour.clone_from(&other.colour);
        }
        Some(z)
    })?;
    if now.zone(&z.id).is_some() {
        z.id = now.new_id(kind);
    }
    Some(z)
}

fn percent_pick(
    desk: Desk,
    label: &'static str,
    usual: &[f64],
    (low, high): (f64, f64),
    get: fn(&Zone) -> f64,
    set: fn(&mut Zone, f64),
) -> impl IntoView {
    view! {
        <Pick label=label now=Signal::derive(move || desk.zone().map(|z| format!("{}%", get(&z))).unwrap_or_default())
            usual=Signal::stored(list(usual, "%")) ask="cd-type-percent" read=read_percent(low, high)
            set=Callback::new(move |v: String| if let Some(n) = number(&v, low, high) {
                desk.change(|z| set(z, n));
            }) />
    }
}

const LEADINGS: [f64; 6] = [100.0, 110.0, 120.0, 130.0, 150.0, 180.0];

/// The text of a text zone. The words picked in it are the ones the bar styles.
#[component]
pub fn ZoneText(desk: Desk, words: RwSignal<Picked>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let el = NodeRef::<html::Textarea>::new();
    let text = Memo::new(move |_| desk.zone().map(|z| z.text()).unwrap_or_default());
    // The browser counts in UTF-16.
    let chars = |s: &str, units: u32| {
        let mut left = units as usize;
        s.chars()
            .take_while(|c| {
                let fits = left > 0;
                left = left.saturating_sub(c.len_utf16());
                fits
            })
            .count()
    };
    let read = move || {
        let Some(e) = el.get_untracked() else { return };
        let v = e.value();
        let at = |u: Option<u32>| chars(&v, u.unwrap_or(0));
        let now = Picked(
            at(e.selection_start().ok().flatten()),
            at(e.selection_end().ok().flatten()),
        );
        if words.get_untracked() != now {
            words.set(now);
        }
    };
    let open = RwSignal::new(false);
    let none = RwSignal::new(String::new());
    let fields = Signal::derive(move || {
        let lang = ui.lang.get();
        [
            "first name",
            "name",
            "workshop",
            "month",
            "role",
            "team",
            "president",
        ]
        .iter()
        .map(|f| {
            let key = format!("cd-field-{}", f.replace(' ', "-"));
            (
                format!("{{{f}}}"),
                format!("{}\n{{{f}}}", t(lang, &key, None)),
            )
        })
        .collect::<Vec<_>>()
    });
    let insert = Callback::new(move |field: String| {
        let Picked(from, to) = words.get_untracked();
        let now: Vec<char> = text.get_untracked().chars().collect();
        let (from, to) = (from.min(now.len()), to.min(now.len()));
        let new: String = now[..from]
            .iter()
            .copied()
            .chain(field.chars())
            .chain(now[to..].iter().copied())
            .collect();
        desk.change(|z| z.retype(&new));
        let end = from + field.chars().count();
        words.set(Picked(end, end));
    });
    view! {
        <div class="field">
            <label class="field-label t-label" for="cd-text">{tr("cd-text-label")}</label>
            <div class="field-box cd-field">
                <textarea id="cd-text" class="field-input t-body" rows="1" dir="auto" node_ref=el
                    prop:value=move || text.get()
                    on:input=move |ev| {
                        let v = event_target_value(&ev);
                        desk.change(|z| z.retype(&v));
                        read();
                    }
                    on:select=move |_| read()
                    on:keyup=move |_| read()
                    on:pointerup=move |_| read()></textarea>
            </div>
        </div>
        <div class="cd-quiet menu-anchor">
            <Button label=tr("cd-insert") kind=ButtonKind::Quiet on_click=Callback::new(move |()| open.update(|o| *o = !*o)) />
            <ChoiceMenu title=tr("cd-insert") options=fields value=none open=open phone=false on_pick=insert />
        </div>
        <p class="cd-hint t-caption">{tr("cd-fields")}</p>
    }
}

/// Beside the page: what the picked zone is made of.
#[component]
fn Panel(
    desk: Desk,
    acts: Acts,
    fonts: Signal<Vec<Font>>,
    words: RwSignal<Picked>,
    on_replace: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let font_input = NodeRef::<html::Input>::new();
    let image_input = NodeRef::<html::Input>::new();
    let ask_font = Callback::new(move |()| {
        if let Some(i) = font_input.get_untracked() {
            i.click();
        }
    });
    let design = move || desk.editor().and_then(|e| e.design);
    let file_line = move || {
        design().map(|d| {
            let lang = ui.lang.get();
            let parts = [
                Some(t(lang, "cd-a4", None)),
                Some(size_words(lang, d.size as f64)),
                d.by,
            ];
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            parts.into_iter().flatten().collect::<Vec<_>>().join(sep)
        })
    };
    let kind = Memo::new(move |_| desk.zone().map(|z| z.kind).unwrap_or_default());
    // Another zone: no words are picked in it.
    Effect::new(move |_| {
        desk.picked.track();
        words.set(Picked::default());
    });
    let others =
        move || {
            let lang = ui.lang.get();
            let rows = desk.layout.with(|l| {
                l.zones
                    .iter()
                    .filter(|z| z.kind != "name")
                    .map(|z| (z.id.clone(), zone_name(lang, z)))
                    .collect::<Vec<_>>()
            });
            (!rows.is_empty()).then(|| view! {
            <ListCard>
                {rows.into_iter().map(|(id, name)| view! {
                    <ListRow title=name end=RowEnd::Nothing
                        on_click=Callback::new(move |()| desk.picked.set(Some(id.clone()))) />
                }).collect_view()}
            </ListCard>
        })
        };
    let add_text = Callback::new(move |()| {
        desk.add(
            desk.layout
                .with_untracked(|l| new_text(ui.lang.get_untracked(), l)),
        );
    });
    let last = Memo::new(move |_| !desk.removable());
    let remove = move || {
        view! {
            {move || (!last.get()).then(|| view! {
                <div class="cd-quiet">
                    <Button label=tr("cd-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| desk.remove()) />
                </div>
            })}
        }
    };
    let was = Signal::derive(move || design().map(|d| d.layout).unwrap_or_default());
    let add = move || {
        view! {
            <div class="cd-quiet">
                <Button label=tr("cd-add-text") kind=ButtonKind::Quiet on_click=add_text />
                <Button label=tr("cd-add-image") kind=ButtonKind::Quiet on_click=Callback::new(move |()| {
                    if let Some(i) = image_input.get_untracked() { i.click(); }
                }) />
            </div>
            <AddBack desk=desk was=was />
        }
    };
    let part = move || {
        match kind.get().as_str() {
        "name" => view! {
            <h2 class="t-headline cd-part">{tr("cd-name")}</h2>
            <FontPick desk=desk fonts=fonts on_font=ask_font />
            <SizeAndColour desk=desk />
            <Align desk=desk />
            <Boxes label=tr("cd-long") options=vec![("two", "cd-long-two"), ("shrink", "cd-long-shrink"), ("both", "cd-long-both")]
                now=Signal::derive(move || desk.zone().map(|z| z.long).unwrap_or_default())
                set=Callback::new(move |v: String| desk.change(|z| z.long = v)) />
            <div class="cd-two">
                {percent_pick(desk, "cd-between-lines", &LEADINGS, (50.0, 300.0), |z| z.leading, |z, n| z.leading = n)}
                <Pick label="cd-smallest" now=Signal::derive(move || desk.zone().map(|z| z.smallest.to_string()).unwrap_or_default())
                    usual=Signal::stored(list(&SIZES[..9], "")) ask="cd-type-size" read=read_size()
                    set=Callback::new(move |v: String| if let Some(n) = number(&v, 4.0, 200.0) {
                        desk.change(|z| z.smallest = n);
                    }) />
            </div>
            {remove()}
            <h2 class="t-headline cd-part">{tr("cd-others")}</h2>
            {others}
            {add()}
        }
        .into_any(),
        "text" => view! {
            <h2 class="t-headline cd-part">{tr("cd-text")}</h2>
            <ZoneText desk=desk words=words />
            <div class="cd-two">
                {percent_pick(desk, "cd-spacing", &[0.0, 2.0, 4.0, 6.0, 10.0, 20.0], (-10.0, 50.0), |z| z.spacing, |z, n| z.spacing = n)}
                {percent_pick(desk, "cd-line-height", &LEADINGS, (50.0, 300.0), |z| z.leading, |z, n| z.leading = n)}
            </div>
            <Align desk=desk />
            {remove()}
        }
        .into_any(),
        "code" => view! {
            <h2 class="t-headline cd-part">{tr("cd-code")}</h2>
            <FontPick desk=desk fonts=fonts on_font=ask_font />
            <SizeAndColour desk=desk />
            <Align desk=desk />
            {remove()}
        }
        .into_any(),
        "qr" => view! {
            <h2 class="t-headline cd-part">"QR"</h2>
            <ColourPick desk=desk />
            {remove()}
        }
        .into_any(),
        "image" => view! {
            <h2 class="t-headline cd-part">{tr("cd-image")}</h2>
            {remove()}
        }
        .into_any(),
        // The name was removed, or nothing is picked.
        _ => view! {
            <h2 class="t-headline cd-part">{tr("cd-zones")}</h2>
            {others}
            {add()}
        }
        .into_any(),
    }
    };
    // Two workshops can have one design: what changes, changes for both.
    let also = move || {
        let lang = ui.lang.get();
        let sep = if lang == Lang::Ar { "، " } else { ", " };
        let here = desk.editor().and_then(|e| e.workshop)?.name;
        let mut others = design()?.used_by;
        if let Some(i) = others.iter().position(|w| *w == here) {
            others.remove(i);
        }
        (!others.is_empty()).then(|| {
            let line = said(lang, "cd-also", &[("what", others.join(sep))]);
            view! { <p class="cd-hint t-caption" dir="auto">{line}</p> }
        })
    };
    view! {
        <aside class="cd-panel">
            <div class="cd-file">
                <span class="cd-file-text">
                    <span class="cd-file-name t-body" dir="auto">{move || design().map(|d| d.file)}</span>
                    <span class="cd-file-line t-label-regular">{file_line}</span>
                </span>
                <Button label=tr("cd-replace") kind=ButtonKind::Quiet on_click=on_replace />
            </div>
            {also}
            {part}
            <FileInput node=font_input accept=".ttf,.otf,.woff,.woff2" on_file=acts.font />
            <FileInput node=image_input accept=".png,.jpg,.jpeg,.svg" on_file=acts.image />
        </aside>
    }
}

/// A hidden file field; the same file can be picked twice.
#[component]
pub fn FileInput(
    node: NodeRef<html::Input>,
    accept: &'static str,
    on_file: Callback<web_sys::File>,
) -> impl IntoView {
    let on_pick = move |_| {
        let Some(i) = node.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        i.set_value("");
        if let Some(f) = file {
            on_file.run(f);
        }
    };
    view! { <input type="file" accept=accept hidden node_ref=node on:change=on_pick /> }
}

pub const PAGE_KINDS: &str = ".pdf,.png,.jpg,.jpeg,.svg";

/// No page yet, or the last one couldn't be used: what is wrong, and where to drop one
/// (113:10356, errors under it).
#[component]
pub fn DropPage(
    sending: RwSignal<Option<Sending>>,
    problem: RwSignal<Option<Problem>>,
    send: Callback<web_sys::File>,
    stop: Callback<()>,
    fit: Callback<()>,
    again: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<html::Input>::new();
    let ask = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let over = RwSignal::new(false);
    let on_drop = move |ev: web_sys::DragEvent| {
        ev.prevent_default();
        over.set(false);
        if let Some(f) = ev
            .data_transfer()
            .and_then(|d| d.files())
            .and_then(|f| f.get(0))
        {
            send.run(f);
        }
    };
    let what = move || {
        let lang = ui.lang.get();
        problem.get().map(|p| {
            let (words, one, two) = match p {
                Problem::Kind(name) => (said(lang, "cd-wrong-kind", &[("name", name)]), None, None),
                Problem::Large(size) => (
                    said(lang, "cd-too-large", &[("size", size_words(lang, size))]),
                    None,
                    None,
                ),
                Problem::NotA4(w, h) => (
                    said(lang, "cd-not-a4", &[("w", w.to_string()), ("h", h.to_string())]),
                    Some(("cd-fit", fit)),
                    Some(("cd-upload-another", ask)),
                ),
                Problem::Stopped => (t(lang, "cd-stopped", None), Some(("me-retry", again)), None),
                Problem::Other(code) => (
                    said(lang, "server-error", &[("code", code)]),
                    Some(("me-retry", again)),
                    None,
                ),
            };
            view! {
                <p class="form-message form-message-error t-label-regular cd-problem" role="alert">
                    <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                </p>
                {one.map(|(k, cb)| view! {
                    <div class="cd-ways">
                        <Button label=tr(k) kind=ButtonKind::Secondary on_click=cb />
                        {two.map(|(k, cb)| view! { <Button label=tr(k) kind=ButtonKind::Quiet on_click=cb /> })}
                    </div>
                })}
            }
        })
    };
    let zone = move || match sending.get() {
        Some(s) => {
            let lang = ui.lang.get();
            let done = crate::shared::drive::percent(s.sent, s.total);
            view! {
                <h2 class="t-title" dir="auto">{said(lang, "cd-uploading", &[("name", s.name)])}</h2>
                <div class="cd-progress" role="progressbar" aria-valuemin="0" aria-valuemax="100" aria-valuenow=done.to_string()>
                    <span style=format!("inline-size: {done}%;")></span>
                </div>
                <p class="t-body">{said(lang, "cd-of", &[("done", size_words(lang, s.sent)), ("all", size_words(lang, s.total))])}</p>
                <Button label=tr("edit-cancel") kind=ButtonKind::Quiet on_click=stop />
            }
            .into_any()
        }
        None => view! {
            <h2 class="t-title">{tr("cd-drop")}</h2>
            <p class="t-body">{tr("cd-drop-line")}</p>
            <Button label=tr("cd-choose") kind=ButtonKind::Secondary on_click=ask />
        }
        .into_any(),
    };
    view! {
        {what}
        <div class="cd-drop" class:cd-over=move || over.get()
            on:dragover=move |ev| { ev.prevent_default(); over.set(true); }
            on:dragleave=move |_| over.set(false)
            on:drop=on_drop>{zone}</div>
        <FileInput node=input accept=PAGE_KINDS on_file=send />
    }
}

#[component]
pub fn CertificateDesign(
    desk: Desk,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let words_picked = RwSignal::new(Picked::default());
    let editor = Memo::new(move |_| desk.editor().unwrap_or_default());
    let fonts = Signal::derive(move || editor.with(|e| e.fonts.clone()));
    let design = Memo::new(move |_| editor.with(|e| e.design.clone()));
    let for_workshop = Memo::new(move |_| editor.with(|e| e.workshop.is_some()));
    // Whose name the page shows.
    let who = RwSignal::new("sample".to_string());
    let words = Signal::derive(move || {
        editor.with(|e| Words {
            name: match who.get().as_str() {
                "longest" => e
                    .longest
                    .clone()
                    .unwrap_or_else(|| "Abderrahmane Benmohamed-Bouzid".into()),
                "arabic" => "سارة مزيان".into(),
                _ => SAMPLE_NAME.into(),
            },
            workshop: e
                .workshop
                .as_ref()
                .map_or_else(|| "Embedded Systems".into(), |w| w.name.clone()),
            month: e
                .workshop
                .as_ref()
                .and_then(|w| w.month.as_deref())
                .map(month_words)
                .unwrap_or_else(|| "December 2026".into()),
            role: "Mentor".into(),
            team: "Volt".into(),
            president: e.president.clone().unwrap_or_default(),
            code: SAMPLE_CODE.into(),
        })
    });
    let own_look = Signal::derive(move || Look {
        page: Some(desk.page.get().unwrap_or_default()),
        fonts: fonts.get(),
        images: desk.images.get(),
    });
    let label = Signal::derive(move || {
        said(
            ui.lang.get(),
            "cd-picture",
            &[("name", words.with(|w| w.name.clone()))],
        )
    });
    let standard = move || {
        view! {
            <div class="cd-paper">
                <CertificateSheet layout=Signal::stored(Layout::standard()) look=Signal::stored(Look::default())
                    words=words fonts_ready=desk.fonts_ready label=label />
            </div>
        }
    };
    let own = move || {
        view! {
            <div class="cd-paper">
                <CertificateSheet layout=desk.layout look=own_look words=words fonts_ready=desk.fonts_ready label=label />
            </div>
        }
    };
    let preview_with = move || {
        view! {
            <div class="cd-boxes">
                <ChoiceGroup label=tr("cd-preview") value=who options=Signal::derive(move || {
                    let lang = ui.lang.get();
                    [("sample", SAMPLE_NAME.to_string()), ("longest", t(lang, "cd-longest", None)), ("arabic", t(lang, "cd-arabic", None))]
                        .into_iter()
                        .map(|(v, label)| ChoiceOption { value: v.into(), label })
                        .collect::<Vec<_>>()
                }) />
            </div>
        }
    };
    // What the page is about, without what changes at every key.
    #[derive(Clone, Copy, PartialEq)]
    enum View {
        Standard,
        Drop,
        Uploaded,
        Zones,
    }
    let may_edit = Memo::new(move |_| editor.with(|e| e.may_edit) && !phone);
    let view_now = Memo::new(move |_| {
        if desk.which.with(|w| w == "standard") {
            View::Standard
        } else if desk.sending.with(Option::is_some)
            || desk.problem.with(Option::is_some)
            || desk.replacing.get()
            || design.with(Option::is_none)
        {
            View::Drop
        } else if desk.layout.with(|l| l.zones.is_empty()) {
            View::Uploaded
        } else {
            View::Zones
        }
    });
    // A design by itself, before its zones: its name comes with it (126:23532).
    let naming = Memo::new(move |_| {
        !phone && !for_workshop.get() && matches!(view_now.get(), View::Drop | View::Uploaded)
    });
    let replace = Callback::new(move |()| {
        desk.problem.set(None);
        desk.replacing.set(true);
    });
    let uploaded_row = move || {
        let lang = ui.lang.get();
        design.get().map(|d: Design| {
            let line = said(
                lang,
                if d.fitted { "cd-inside-a4" } else { "cd-landscape" },
                &[
                    ("w", d.width.to_string()),
                    ("h", d.height.to_string()),
                    ("size", size_words(lang, d.size as f64)),
                ],
            );
            view! { <ListCard><ListRow title=d.file end=RowEnd::Value(Signal::stored(line)) /></ListCard> }
        })
    };
    let failed = move || {
        desk.failed.get().map(|code| {
            view! {
                <p class="cd-failed t-body" role="alert">{said(ui.lang.get(), "cd-not-saved", &[("code", code)])}</p>
            }
        })
    };
    // The designs uploaded before, but the one there.
    let menu_open = RwSignal::new(false);
    let none_picked = RwSignal::new(String::new());
    let before = Signal::derive(move || {
        let now = design.with(|d| d.as_ref().map(|d| d.id.clone()));
        desk.others
            .get()
            .into_iter()
            .filter(|(id, _)| Some(id) != now.as_ref())
            .collect::<Vec<_>>()
    });
    let uploaded_before = move || {
        (!before.with(Vec::is_empty)).then(|| {
            view! {
                <div class="cd-ways">
                    <span class="menu-anchor">
                        <Button label=tr("cd-before") kind=ButtonKind::Quiet
                            on_click=Callback::new(move |()| menu_open.update(|o| *o = !*o)) />
                        <ChoiceMenu title=tr("cd-before") options=before value=none_picked open=menu_open phone=false
                            on_pick=acts.choose />
                    </span>
                </div>
            }
        })
    };
    let body = move || {
        let edits = may_edit.get();
        match view_now.get() {
            View::Standard => view! { {standard()}{preview_with()} }.into_any(),
            View::Drop if !edits => view! {
                <StateBlock icon=Icon::Image title=tr("cd-none") body=tr("cd-none-line") />
            }
            .into_any(),
            View::Drop => view! {
                <DropPage sending=desk.sending problem=desk.problem send=acts.send stop=acts.stop fit=acts.fit again=acts.again />
                {move || (desk.sending.with(Option::is_none) && for_workshop.get()).then(uploaded_before)}
                {move || (desk.replacing.get() && desk.sending.with(Option::is_none)).then(|| view! {
                    <div class="cd-ways">
                        <Button label=tr("cd-keep") kind=ButtonKind::Quiet
                            on_click=Callback::new(move |()| { desk.replacing.set(false); desk.problem.set(None); }) />
                    </div>
                })}
            }
            .into_any(),
            View::Uploaded => view! {
                {own()}
                <div class="cd-uploaded">{uploaded_row}</div>
                {edits.then(|| view! {
                    <div class="cd-ways">
                        <Button label=tr("cd-upload-another") kind=ButtonKind::Quiet on_click=replace />
                        <Button label=tr("cd-place") on_click=acts.place />
                    </div>
                })}
            }
            .into_any(),
            View::Zones if edits => view! {
                <div class="cd-paper">
                    <CertificateSheet layout=desk.layout look=own_look words=words fonts_ready=desk.fonts_ready label=label>
                        <Frames desk=desk words=words_picked fonts=fonts />
                    </CertificateSheet>
                </div>
                {preview_with()}
            }
            .into_any(),
            View::Zones => view! { {own()}{(!phone).then(preview_with)} }.into_any(),
        }
    };
    let choice = move || {
        let lang = ui.lang.get();
        let one = move |value: &'static str, key: &'static str| {
            let on = move || desk.which.with(|w| w == value);
            view! {
                <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=on
                    aria-checked=move || if on() { "true" } else { "false" }
                    on:click=move |_| desk.which.set(value.into())>{t(lang, key, None)}</button>
            }
        };
        view! {
            <div class="choice" role="radiogroup" aria-label=t(lang, "cd-title", None)>
                {one("standard", "cd-standard")}
                {one("own", "cd-own")}
            </div>
        }
    };
    let save = move || {
        // Nothing to save while a page is on its way.
        let there = may_edit.get() && matches!(view_now.get(), View::Zones | View::Standard);
        (there && design.with(Option::is_some)).then(|| {
            view! {
                <Button label=tr("cd-save") busy=desk.saving disabled=Signal::derive(move || !desk.changed() || offline.get())
                    on_click=acts.save />
            }
        })
    };
    let title = move || {
        editor.with(|e| match (&e.workshop, &e.design) {
            (Some(w), _) => w.name.clone(),
            (None, Some(d)) => d.name.clone(),
            (None, None) if desk.which.with(|w| w == "standard") => {
                t(ui.lang.get(), "cd-standard", None)
            }
            _ => String::new(),
        })
    };
    let ready = Memo::new(move |_| desk.state.with(|s| matches!(s, Load::Ready(_))));
    let phone_rows = move || {
        let lang = ui.lang.get();
        let sep = if lang == Lang::Ar { "، " } else { ", " };
        let l = desk.layout.get();
        let long = l
            .zones
            .iter()
            .find(|z| z.kind == "name")
            .map(|z| match z.long.as_str() {
                "two" => "cd-p-two",
                "shrink" => "cd-long-shrink",
                _ => "cd-p-both",
            });
        // One sentence: only its first word starts with a capital.
        let zones = l
            .zones
            .iter()
            .enumerate()
            .map(|(i, z)| {
                let n = if z.kind == "name" {
                    t(lang, "cd-p-name", None)
                } else {
                    zone_name(lang, z)
                };
                if i == 0 || z.kind == "qr" {
                    n
                } else {
                    lower_first(&n)
                }
            })
            .collect::<Vec<_>>()
            .join(sep);
        design.get().filter(|_| desk.which.with(|w| w == "own")).map(|d| {
            view! {
                <ListCard>
                    <ListRow title=t(lang, "cd-p-file", None) end=RowEnd::Value(Signal::stored(d.file)) />
                    {long.map(|k| view! { <ListRow title=t(lang, "cd-p-long", None) end=RowEnd::Value(tr(k)) /> })}
                    {(!l.zones.is_empty()).then(|| view! {
                        <ListRow title=t(lang, "cd-p-zones", None) end=RowEnd::Value(Signal::stored(zones)) />
                    })}
                </ListCard>
            }
        })
    };
    let main = move || {
        let lang = ui.lang.get();
        let page = desk.state.with(|s| match s {
            Load::Loading => {
                Some(view! { <div class="cd-paper cd-loading" aria-busy="true"></div> }.into_any())
            }
            Load::Error(code) => Some(load_error(lang, "cd-error", code.clone(), acts.retry)),
            Load::Ready(_) => None,
        });
        page.unwrap_or_else(|| {
            if phone {
                view! {
                    {body}
                    {phone_rows}
                    {editor.with(|e| e.may_edit).then(|| view! { <p class="cd-note t-label-regular">{tr("cd-on-pc")}</p> })}
                }
                .into_any()
            } else {
                if naming.get() {
                    return view! {
                        <div class="cd-name"><TextField label=tr("cs-name") value=desk.name disabled=Signal::derive(move || !may_edit.get()) /></div>
                        {failed}
                        {body}
                    }
                    .into_any();
                }
                view! {
                    <div class="cd-row">
                        {move || (for_workshop.get() && may_edit.get()).then(choice)}
                        <span class="cd-save">{save}</span>
                    </div>
                    {failed}
                    {body}
                }
                .into_any()
            }
        })
    };
    // Rebuilt only when what is read arrives, not at every change. It is read with `get`:
    // `track` on a memo nobody has read yet hears nothing, and the page loaded for ever.
    let stage = Memo::new(move |_| {
        ready.get();
        desk.state.with(|s| match s {
            Load::Loading => String::new(),
            Load::Error(c) => c.clone(),
            Load::Ready(_) if naming.get() => "new".into(),
            Load::Ready(_) => "ready".into(),
        })
    });
    view! {
        <div class="cd" class:cd-phone=phone>
            <div class="cd-main">
                {phone.then(|| view! {
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /></nav>
                })}
                <div class="cd-head">
                    {(!phone).then(|| view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back /> })}
                    <h1 class="t-large-title">{move || t(ui.lang.get(), if naming.get() && ready.get() { "cs-new" } else { "cd-title" }, None)}</h1>
                </div>
                {move || (!naming.get()).then(|| view! { <p class="cd-of t-body" dir="auto">{title}</p> })}
                {move || { let _ = stage.get(); untrack(main) }}
            </div>
            {move || (may_edit.get() && ready.get() && view_now.get() == View::Zones).then(|| view! {
                <Panel desk=desk acts=acts fonts=fonts words=words_picked on_replace=replace />
            })}
        </div>
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_lowercase().chain(c).collect())
        .unwrap_or_default()
}

/// Figma's own page (113:9895): night, with the snake's coils in gold.
#[cfg(debug_assertions)]
pub fn sample_page() -> String {
    let coils: String = (0..9)
        .map(|i| {
            let t = f64::from(i);
            format!(
                "<circle cx='{}' cy='{}' r='66'/>",
                552.0 + 36.0 * t + 6.0 * t * (t / 9.0),
                66.0 + 62.0 * t
            )
        })
        .collect();
    format!(
        "data:image/svg+xml,{}",
        js_sys::encode_uri_component(&format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 842 595' width='842' height='595'><rect width='842' height='595' fill='#171F29'/><g fill='none' stroke='#6B5A33' stroke-width='9'>{coils}</g></svg>"
        ))
    )
}

/// `#certdesign-*`.
#[cfg(debug_assertions)]
#[component]
pub fn CertificateDesignPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    use wameedh_supa::certificates::ForWorkshop;
    let pc = use_pc().get_untracked();
    let picture = sample_page();
    let mut layout = Layout::first(true);
    let kind = state.as_str();
    if let Some(z) = layout.zones.iter_mut().find(|z| z.kind == "text") {
        z.restyle(13, 23, |r| r.bold = true);
        z.restyle(25, 32, |r| r.italic = true);
        if kind != "text" {
            z.restyle(0, 0, |r| (r.bold, r.italic) = (false, false));
        }
    }
    if matches!(
        kind,
        "uploaded"
            | "newuploaded"
            | "new"
            | "upload"
            | "uploading"
            | "wrong"
            | "large"
            | "nota4"
            | "stopped"
    ) {
        layout.zones.clear();
    }
    let font = |id: &str, family: &str, weight, italic| Font {
        id: id.into(),
        family: family.into(),
        weight,
        italic,
        by: Some("Rania Saidi".into()),
    };
    let fonts = vec![
        font("p1", "Playfair Display", 400, false),
        font("p2", "Playfair Display", 700, false),
        font("p3", "Playfair Display", 400, true),
        font("p4", "Playfair Display", 700, true),
        font("a1", "Amiri", 400, false),
        font("a2", "Amiri", 700, false),
    ];
    let none = matches!(
        kind,
        "new"
            | "upload"
            | "uploading"
            | "wrong"
            | "large"
            | "nota4"
            | "stopped"
            | "none"
            | "standard"
    );
    let editor = Editor {
        may_edit: kind != "readonly" && kind != "none",
        workshop: (!matches!(kind, "new" | "newuploaded" | "alone")).then(|| ForWorkshop {
            id: "python".into(),
            name: "Python for engineers".into(),
            month: Some("2026-11".into()),
            design: None,
        }),
        design: (!none).then(|| Design {
            id: "d".into(),
            name: "Python for engineers".into(),
            width: 3508,
            height: 2480,
            layout,
            file: "python-certificate.pdf".into(),
            size: 2_400_000,
            mime: "application/pdf".into(),
            by: Some("Rania Saidi".into()),
            on: "2026-11-02".into(),
            used_by: match kind {
                "shared" => vec!["Python for engineers".into(), "Robotics contest".into()],
                _ => vec!["Python for engineers".into()],
            },
            ..Design::default()
        }),
        longest: Some("Abderrahmane Benmohamed-Bouzid El Mokrani".into()),
        president: Some("Yacine Ouali".into()),
        fonts,
    };
    let desk = Desk::new();
    desk.page.set(Some(picture));
    desk.others.set(vec![
        ("r".into(), "Robotics contest 2027".into()),
        ("a".into(), "Achievement, dark".into()),
    ]);
    match kind {
        "loading" => {}
        "error" => desk.state.set(Load::Error("D-503".into())),
        _ => desk.show(editor),
    }
    if kind != "standard" && !matches!(kind, "loading" | "error") {
        desk.which.set("own".into());
    }
    if kind == "new" {
        desk.name.set("Achievement, dark".into());
    }
    if kind == "text" {
        desk.picked.set(Some("line".into()));
    }
    if kind == "colour" {
        provide_context(crate::controls::PickerOpen);
    }
    if matches!(kind, "qr" | "nocheck" | "noname") {
        desk.picked.set(Some("qr".into()));
        let gone: &[&str] = match kind {
            "nocheck" => &["qr", "code"],
            "noname" => &["name"],
            _ => {
                desk.change(|z| z.colour = "#3E4C5E".into()); // printed
                &[]
            }
        };
        for id in gone {
            desk.picked.set(Some(id.to_string()));
            desk.remove();
        }
    }
    match kind {
        "uploading" => desk.sending.set(Some(Sending {
            name: "python-certificate.pdf".into(),
            sent: 1_600_000.0,
            total: 2_700_000.0,
        })),
        "wrong" => desk
            .problem
            .set(Some(Problem::Kind("certificate.psd".into()))),
        "large" => desk.problem.set(Some(Problem::Large(28_000_000.0))),
        "nota4" => desk.problem.set(Some(Problem::NotA4(1920, 1080))),
        "stopped" => desk.problem.set(Some(Problem::Stopped)),
        "notsaved" => desk.failed.set(Some("D-503".into())),
        _ => {}
    }
    let nothing = Callback::new(|()| ());
    let file = Callback::new(|_: web_sys::File| ());
    let acts = Acts {
        send: file,
        stop: nothing,
        fit: nothing,
        again: nothing,
        place: Callback::new(move |()| {
            desk.layout.set(Layout::first(true));
            desk.picked.set(Some("name".into()));
        }),
        font: file,
        image: file,
        save: nothing,
        choose: Callback::new(|_| ()),
        retry: nothing,
        back: nothing,
    };
    let screen = view! { <CertificateDesign desk=desk acts=acts offline=Signal::stored(kind == "offline") phone=!pc /> };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media])
            selected=RwSignal::new("workshop-management")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_has_a_few_main_colours() {
        let of = |c: [u8; 3], n: usize| [c[0], c[1], c[2], 255].repeat(n);
        let page = [
            of([26, 33, 39], 900),
            of([110, 93, 42], 80),
            of([112, 94, 44], 15),
            of([200, 10, 10], 2),
            [0, 0, 0, 0].repeat(300),
        ]
        .concat();
        assert_eq!(main_colours(&page), ["#1A2127", "#6E5D2A"]); // printed
        assert!(main_colours(&[]).is_empty());
        assert!(near("#FFFFFF", "#F8F8F8") && !near("#FFFFFF", "#6E5D2A")); // printed
    }

    #[test]
    fn reads_what_is_typed() {
        assert_eq!(number("110%", 50.0, 300.0), Some(110.0));
        assert_eq!(number(" 1,56 ", 0.0, 10.0), Some(1.6));
        assert_eq!(number("900", 4.0, 200.0), None);
    }

    #[test]
    fn a_frame_is_moved_and_pulled() {
        let z = Layout::first(true).zones[0].clone();
        let moved = pulled(&z, None, 10.4, -500.0);
        assert_eq!((moved.x, moved.y, moved.w), (70.0, 0.0, 440.0));
        let left = pulled(&z, Some((true, false, false, false)), 40.0, 9.0);
        assert_eq!((left.x, left.w, left.h), (100.0, 400.0, 110.0));
        let past = pulled(&z, Some((true, false, false, false)), 900.0, 0.0);
        assert_eq!(
            (past.x, past.w),
            (492.0, 8.0),
            "never through its other side"
        );
        let qr = Layout::first(true).zones[2].clone();
        let big = pulled(&qr, Some((false, false, true, true)), 10.0, 70.0);
        assert_eq!((big.w, big.h), (100.0, 100.0), "a QR stays square");
    }

    #[test]
    fn a_family_is_said_once_with_its_styles() {
        let style = |id: &str, weight, italic| Font {
            id: id.into(),
            family: "Amiri".into(),
            weight,
            italic,
            by: Some("Rania Saidi".into()),
        };
        let fonts = [
            style("b", 700, false),
            style("i", 400, true),
            style("r", 400, false),
        ];
        let all = families(Lang::En, &fonts);
        assert_eq!(all.len(), 4);
        assert_eq!(all[3].0, "r");
        let plain = all[3].1.replace(['\u{2068}', '\u{2069}'], "");
        assert!(plain.contains("Rania Saidi, 3 styles"), "{plain}");
        assert_eq!(styles(&fonts, "i").len(), 3);
        assert_eq!(style_words(600, true), "SemiBold Italic");
    }

    #[test]
    fn sizes_are_said_in_words() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(plain(size_words(Lang::En, 2_400_000.0)), "2.4 MB");
        assert_eq!(plain(size_words(Lang::En, 80_000.0)), "80 KB");
    }
}
