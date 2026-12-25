//! The page written for Typst: each zone at its place, in the order of the design.

use qrcode::{EcLevel, QrCode, types::Color};
use typst::text::{Font, FontStretch, FontStyle, FontVariant, FontWeight};

use crate::{CantDraw, Certificate, Page, Run, Words, Zone, bundled, family_of};

const WIDE: f64 = 841.89;
const HIGH: f64 = 595.28;

type Files = Vec<(String, Vec<u8>)>;

/// Words as Typst reads them: nothing in them is a command.
fn quoted(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if c.is_control() => {}
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// `#RRGGBB`, or the ink when it is anything else.
fn colour(c: &str) -> String {
    let ok = c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit());
    format!("rgb(\"{}\")", if ok { c } else { "#0B1422" })
}

/// The page, and what is behind every zone.
pub fn page(page: Option<&Page>) -> (String, Files) {
    let paper = match page {
        // The standard one's, as Figma draws it.
        None => "#EEF2F8",
        Some(p) => p.paper.as_deref().unwrap_or("#FFFFFF"),
    };
    let mut text = format!(
        "#set page(width: {WIDE}pt, height: {HIGH}pt, margin: 0pt, fill: {})\n\
         #set par(leading: 0pt, spacing: 0pt)\n#set block(spacing: 0pt)\n",
        colour(paper)
    );
    let mut files = Vec::new();
    if let Some(p) = page {
        let name = format!("page.{}", p.picture.kind.ending());
        let fit = if p.fitted { "contain" } else { "stretch" };
        text.push_str(&format!(
            "#place(image(\"{name}\", width: {WIDE}pt, height: {HIGH}pt, fit: \"{fit}\"))\n"
        ));
        files.push((name, p.picture.bytes.clone()));
    }
    (text, files)
}

/// A field's words in what the design says.
pub fn filled(text: &str, w: &Words) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find('}') else { break };
        let value = match &rest[1..end] {
            "name" => &w.name,
            "first name" => &w.first_name,
            "workshop" => &w.workshop,
            "month" => &w.month,
            "role" => &w.role,
            "team" => &w.team,
            "president" => &w.president,
            _ => {
                // Not a field: a brace the writer meant.
                out.push('{');
                rest = &rest[1..];
                continue;
            }
        };
        out.push_str(value);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

/// What the words of a zone, or some of them, look like.
struct Look<'a> {
    font: &'a str,
    weight: u16,
    italic: bool,
    size: f64,
    colour: &'a str,
    spacing: f64,
    underline: bool,
}

struct Desk<'a> {
    of: &'a Certificate,
}

impl Desk<'_> {
    fn family(&self, font: &str) -> &str {
        match font {
            "plex_sans_arabic" => "IBM Plex Sans Arabic",
            "plex_mono" => "IBM Plex Mono",
            f => self
                .of
                .fonts
                .iter()
                .find(|(id, _)| id == f)
                .map_or("IBM Plex Sans", |(_, u)| &u.family),
        }
    }

    /// How far above and below its middle a font's letters sit, as a browser reads it: half
    /// the difference goes to the line's upper part.
    fn lean(&self, look: &Look) -> f64 {
        let family = self.family(look.font);
        let style = if look.italic {
            FontStyle::Italic
        } else {
            FontStyle::Normal
        };
        let variant = FontVariant::new(
            style,
            FontWeight::from_number(look.weight),
            FontStretch::NORMAL,
        );
        let mine = self.of.fonts.iter().map(|(_, u)| &u.font);
        let font: Option<&Font> = mine
            .chain(bundled())
            .filter(|f| family_of(f) == family)
            .min_by_key(|f| {
                let v = f.info().variant;
                (v.style != variant.style, v.weight.distance(variant.weight))
            });
        font.and_then(|f| ttf_parser::Face::parse(f.data(), 0).ok())
            .map_or(0.375, |t| {
                (f64::from(t.ascender()) + f64::from(t.descender()))
                    / f64::from(t.units_per_em().max(1))
                    / 2.0
            })
    }

    /// The settings of `text`, for lines `leading` percent of the size apart.
    fn look(&self, look: &Look, leading: f64, sized: &str) -> String {
        let half = leading / 200.0;
        let lean = self.lean(look);
        let mut out = format!(
            "font: ({}, \"IBM Plex Sans\", \"IBM Plex Sans Arabic\"), weight: {}, size: {sized}, fill: {}, \
             top-edge: {:.4}em, bottom-edge: {:.4}em",
            quoted(self.family(look.font)),
            look.weight.clamp(100, 900),
            colour(look.colour),
            half + lean,
            lean - half,
        );
        if look.italic {
            out.push_str(", style: \"italic\"");
        }
        if look.spacing != 0.0 {
            out.push_str(&format!(", tracking: {:.4}em", look.spacing / 100.0));
        }
        out
    }

    fn of_zone<'z>(&self, z: &'z Zone) -> Look<'z> {
        Look {
            font: &z.font,
            weight: z.weight,
            italic: z.italic,
            size: z.size,
            colour: &z.colour,
            spacing: z.spacing,
            underline: false,
        }
    }

    fn run(&self, z: &Zone, r: &Run) -> String {
        let look = Look {
            font: r.font.as_deref().unwrap_or(&z.font),
            weight: if r.bold { 700 } else { z.weight },
            italic: r.italic || z.italic,
            size: r.size.unwrap_or(z.size),
            colour: r.colour.as_deref().unwrap_or(&z.colour),
            spacing: r.spacing.unwrap_or(z.spacing),
            underline: r.underline,
        };
        let settings = self.look(&look, z.leading, &format!("{}pt", look.size));
        let words = quoted(&filled(&r.text, &self.of.words));
        let text = format!("text({settings}, {words})");
        if look.underline {
            format!("underline({text})")
        } else {
            text
        }
    }
}

/// Which side the words stand on. A certificate is laid out left to right (R52), whatever the
/// letters of the name.
fn side(align: &str) -> &'static str {
    match align {
        "centre" => "center",
        "end" => "right",
        _ => "left",
    }
}

/// The size a long name is drawn at, and how much its second line pushes down. The app does
/// the same sums (`fitted` in `certificate_sheet.rs`).
const FIT: &str = r#"
#let fit(how, named, name, w, size, low, lead) = {
  let ok(s) = if how == "shrink" { measure(named(s, name)).width <= w } else {
    name.split(" ").all(p => measure(named(s, p)).width <= w) and measure(block(width: w, named(s, name))).height <= (2 * lead * s + 0.5) * 1pt
  }
  let s = size
  if how != "two" { while s > low and not ok(s) { s = calc.max(low, s - 0.5) } }
  s
}
#let drop(named, name, w, s, lead) = calc.max(0pt, measure(block(width: w, named(s, name))).height - lead * s * 1pt)
"#;

/// The QR as squares of ink, no plate behind (R41).
fn qr(link: &str, ink: &str) -> Result<Vec<u8>, CantDraw> {
    let code = QrCode::with_error_correction_level(link, EcLevel::M).map_err(|_| CantDraw)?;
    let wide = code.width();
    let mut path = String::new();
    for (i, c) in code.to_colors().iter().enumerate() {
        if *c == Color::Dark {
            path.push_str(&format!("M{} {}h1v1h-1z", i % wide, i / wide));
        }
    }
    let ink = &colour(ink)[5..12];
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {wide} {wide}\" width=\"{wide}\" height=\"{wide}\"><path fill=\"{ink}\" d=\"{path}\"/></svg>"
    )
    .into_bytes())
}

pub fn sheet(c: &Certificate) -> Result<(String, Files), CantDraw> {
    let (mut text, mut files) = page(c.page.as_ref());
    let desk = Desk { of: c };
    text.push_str(FIT);
    let name = c.layout.zones.iter().find(|z| z.kind == "name");
    if let Some(z) = name {
        // The name at a size, how large it is drawn, and how much lower what follows it goes
        // once it takes a second line.
        text.push_str(&format!(
            "#let named(s, words) = text({}, words)\n\
             #let name = {}\n\
             #let size() = fit(\"{}\", named, name, {}pt, {}, {}, {})\n\
             #let lower() = drop(named, name, {}pt, size(), {})\n",
            desk.look(&desk.of_zone(z), z.leading, "s * 1pt"),
            quoted(&c.words.name),
            match z.long.as_str() {
                "two" => "two",
                "shrink" => "shrink",
                _ => "both",
            },
            z.w - 2.0 * z.inset,
            z.size,
            z.smallest.min(z.size),
            z.leading / 100.0,
            z.w - 2.0 * z.inset,
            z.leading / 100.0,
        ));
    }
    for z in &c.layout.zones {
        let inset = format!("inset: {}pt, ", z.inset);
        let mut put = |what: String| {
            let (before, lower) = if z.follows && name.is_some() {
                ("#context ", " + lower()")
            } else {
                ("#", "")
            };
            text.push_str(&format!(
                "{before}place(dx: {}pt, dy: {}pt{lower}, block(width: {}pt, height: {}pt, {what}))\n",
                z.x, z.y, z.w, z.h
            ));
        };
        match z.kind.as_str() {
            "name" => put(format!(
                "{inset}align({}, context named(size(), name))",
                side(&z.align)
            )),
            "text" => {
                let runs: Vec<String> = z.runs.iter().map(|r| desk.run(z, r)).collect();
                if !runs.is_empty() {
                    put(format!(
                        "{inset}align({}, {})",
                        side(&z.align),
                        runs.join(" + ")
                    ));
                }
            }
            "code" => {
                let settings = desk.look(&desk.of_zone(z), z.leading, &format!("{}pt", z.size));
                put(format!(
                    "{inset}align({}, text({settings}, {}))",
                    side(&z.align),
                    quoted(&c.words.code)
                ));
            }
            "qr" => {
                let name = format!("qr-{}.svg", files.len());
                files.push((name.clone(), qr(&c.words.link, &z.colour)?));
                let side = z.w.min(z.h);
                put(format!(
                    "image(\"{name}\", width: {side}pt, height: {side}pt)"
                ));
            }
            "image" => {
                let Some((_, p)) = c.images.iter().find(|(id, _)| *id == z.file) else {
                    continue;
                };
                let name = format!("image-{}.{}", files.len(), p.kind.ending());
                files.push((name.clone(), p.bytes.clone()));
                put(format!(
                    "align(center + horizon, image(\"{name}\", width: {}pt, height: {}pt, fit: \"contain\"))",
                    z.w, z.h
                ));
            }
            "mark" => {
                let ink = &colour(&z.colour)[5..12];
                let mark = include_str!("../mark.svg").replace("#000000", ink);
                files.push(("mark.svg".into(), mark.into_bytes()));
                put(format!(
                    "image(\"mark.svg\", width: {}pt, height: {}pt, fit: \"contain\")",
                    z.w, z.h
                ));
            }
            "rule" => put(format!("fill: {}, none", colour(&z.colour))),
            _ => {}
        }
    }
    Ok((text, files))
}
