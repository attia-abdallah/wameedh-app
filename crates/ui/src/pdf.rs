//! A list as a PDF, made on the device. Each page is drawn by the browser and kept as a
//! picture, so Arabic joins and runs from the right exactly as in the app, on every platform.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

/// A4 lying down, in points.
const PAGE: (f64, f64) = (842.0, 595.0);
const MARGIN: f64 = 36.0;
const LINE: f64 = 13.0;
const SIZE: f64 = 9.0;
/// Between two columns.
const GAP: f64 = 12.0;
/// Pixels in a point: sharp when printed.
const SHARP: f64 = 2.5;

pub struct Table {
    pub title: String,
    pub line: String,
    /// Each column's heading and how wide it is beside the others.
    pub heads: Vec<(String, f64)>,
    pub rows: Vec<Vec<String>>,
    pub rtl: bool,
}

/// `text` in lines that fit; a word too long for a line is cut.
fn wrap(text: &str, fits: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out = Vec::new();
    for part in text.lines() {
        let mut line = String::new();
        for word in part.split_whitespace() {
            let longer = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            if fits(&longer) {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                out.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if line.chars().count() > 1 && !fits(&line) {
                    line.pop();
                    out.push(std::mem::replace(&mut line, c.to_string()));
                }
            }
        }
        if !line.is_empty() {
            out.push(line);
        }
    }
    out
}

struct Pen {
    canvas: HtmlCanvasElement,
    ctx: CanvasRenderingContext2d,
    font: String,
    rtl: bool,
    /// Frostlight's, whatever the app shows: a page is printed on white.
    ink: String,
    paper: String,
    rule: String,
}

impl Pen {
    fn font(&self, weight: u32, size: f64) {
        self.ctx
            .set_font(&format!("{weight} {size}px {}", self.font));
    }

    fn colour(&self, c: &str) {
        self.ctx.set_fill_style_str(c);
    }

    fn fits(&self, s: &str, width: f64) -> bool {
        self.ctx.measure_text(s).is_ok_and(|m| m.width() <= width)
    }

    /// `x` counts from the side the language starts at.
    fn text(&self, s: &str, x: f64, y: f64) {
        // Each cell reads in its own direction, on the side the table starts at.
        let arabic = s
            .chars()
            .find(|c| c.is_alphabetic())
            .map_or(self.rtl, |c| ('\u{0590}'..'\u{0900}').contains(&c));
        let dir = if arabic { "rtl" } else { "ltr" };
        let _ = js_sys::Reflect::set(&self.ctx, &"direction".into(), &dir.into());
        self.ctx
            .set_text_align(if self.rtl { "right" } else { "left" });
        let x = if self.rtl { PAGE.0 - x } else { x };
        let _ = self.ctx.fill_text(s, x, y);
    }

    fn rule(&self, y: f64) {
        self.colour(&self.rule);
        self.ctx.fill_rect(MARGIN, y, PAGE.0 - 2.0 * MARGIN, 0.5);
        self.colour(&self.ink);
    }

    fn blank(&self) {
        self.colour(&self.paper);
        self.ctx.fill_rect(0.0, 0.0, PAGE.0, PAGE.1);
        self.colour(&self.ink);
    }

    fn jpeg(&self) -> Option<Vec<u8>> {
        let url = self
            .canvas
            .to_data_url_with_type_and_encoder_options("image/jpeg", &JsValue::from_f64(0.88))
            .ok()?;
        let raw = web_sys::window()?.atob(url.split_once("base64,")?.1).ok()?;
        Some(raw.chars().map(|c| c as u8).collect())
    }
}

/// The whole list; None when the browser can't draw it.
pub async fn table(t: &Table) -> Option<Vec<u8>> {
    let win = web_sys::window()?;
    let doc = win.document()?;
    let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
    let (w, h) = ((PAGE.0 * SHARP) as u32, (PAGE.1 * SHARP) as u32);
    canvas.set_width(w);
    canvas.set_height(h);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.scale(SHARP, SHARP).ok()?;
    // The app's own font, which the app admin may have changed.
    let font = win
        .get_computed_style(&doc.body()?.into())
        .ok()??
        .get_property_value("font-family")
        .ok()?;
    let day = doc.create_element("span").ok()?;
    day.set_attribute("data-theme", "day").ok()?;
    doc.body()?.append_child(&day).ok()?;
    let styles = win.get_computed_style(&day).ok()??;
    let token = |name: &str| styles.get_property_value(name).unwrap_or_default();
    let (ink, paper, rule) = (token("--ink"), token("--plate"), token("--hairline"));
    day.remove();
    let pen = Pen {
        canvas,
        ctx,
        font,
        rtl: t.rtl,
        ink,
        paper,
        rule,
    };
    // A name in the other script may need a font the page hasn't shown yet.
    for weight in [400, 600] {
        let ready = doc
            .fonts()
            .load_with_text(&format!("{weight} {SIZE}px {}", pen.font), "aأ");
        let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
    }

    let shares: f64 = t.heads.iter().map(|h| h.1).sum();
    let room = PAGE.0 - 2.0 * MARGIN - GAP * (t.heads.len().saturating_sub(1)) as f64;
    let mut columns = Vec::new();
    let mut x = MARGIN;
    for (_, share) in &t.heads {
        let width = room * share / shares;
        columns.push((x, width));
        x += width + GAP;
    }
    let bottom = PAGE.1 - MARGIN - LINE;
    let mut pages = Vec::new();

    let heads = |y: f64| {
        pen.font(600, SIZE);
        for ((head, _), (x, _)) in t.heads.iter().zip(&columns) {
            pen.text(head, *x, y + SIZE);
        }
        pen.rule(y + LINE + 2.0);
        pen.font(400, SIZE);
        y + LINE + 8.0
    };
    pen.blank();
    pen.font(600, 16.0);
    pen.text(&t.title, MARGIN, MARGIN + 14.0);
    pen.font(400, SIZE);
    pen.text(&t.line, MARGIN, MARGIN + 30.0);
    let mut y = heads(MARGIN + 44.0);
    let top = MARGIN + LINE + 8.0;
    let number = |n: usize| pen.text(&n.to_string(), MARGIN, PAGE.1 - MARGIN + 4.0);

    for row in &t.rows {
        let cells: Vec<Vec<String>> = row
            .iter()
            .zip(&columns)
            .map(|(c, (_, width))| wrap(c, |s| pen.fits(s, *width)))
            .collect();
        let lines = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
        let tall = lines as f64 * LINE;
        // A row stays in one piece, unless a page can't hold it.
        let mut fresh = y + tall > bottom && tall <= bottom - top;
        for i in 0..lines {
            if fresh || y + LINE > bottom {
                number(pages.len() + 1);
                pages.push(pen.jpeg()?);
                pen.blank();
                y = heads(MARGIN);
                fresh = false;
            }
            for (cell, (x, _)) in cells.iter().zip(&columns) {
                if let Some(s) = cell.get(i) {
                    pen.text(s, *x, y + SIZE);
                }
            }
            y += LINE;
        }
        pen.rule(y + 2.0);
        y += 7.0;
    }
    number(pages.len() + 1);
    pages.push(pen.jpeg()?);
    let pages: Vec<_> = pages
        .iter()
        .map(|jpeg| Leaf {
            jpeg,
            size: (w, h),
            grey: false,
            page: PAGE,
        })
        .collect();
    Some(file(&pages))
}

/// How many pixels a JPEG is across and down, and how many colours it has.
fn jpeg_size(b: &[u8]) -> Option<(u32, u32, u8)> {
    let mut at = 2;
    while b.get(at) == Some(&0xFF) {
        let kind = *b.get(at + 1)?;
        let two = |i: usize| Some(u32::from(*b.get(i)?) * 256 + u32::from(*b.get(i + 1)?));
        // The frame's own mark; the others in between hold tables.
        if (0xC0..=0xCF).contains(&kind) && ![0xC4, 0xC8, 0xCC].contains(&kind) {
            return Some((two(at + 7)?, two(at + 5)?, *b.get(at + 9)?));
        }
        at += 2 + two(at + 2)? as usize;
    }
    None
}

/// Pictures as one PDF, each as large as an A4 page lets it be, the page turned as it is.
/// None when one isn't a JPEG.
pub fn pictures(jpegs: &[Vec<u8>]) -> Option<Vec<u8>> {
    let pages: Option<Vec<_>> = jpegs
        .iter()
        .map(|jpeg| {
            let (w, h, colours) = jpeg_size(jpeg).filter(|s| s.0 > 0 && s.1 > 0)?;
            matches!(colours, 1 | 3).then_some(Leaf {
                jpeg,
                size: (w, h),
                grey: colours == 1,
                page: if w > h { PAGE } else { (PAGE.1, PAGE.0) },
            })
        })
        .collect();
    Some(file(&pages?))
}

/// A page of the file: its picture, in pixels, in the middle of a page in points.
struct Leaf<'a> {
    jpeg: &'a [u8],
    size: (u32, u32),
    grey: bool,
    page: (f64, f64),
}

/// The pages as one PDF, each a picture as large as its page.
fn file(pages: &[Leaf]) -> Vec<u8> {
    let mut out = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n".to_vec();
    let mut places = Vec::new();
    let mut object = |head: String, stream: Option<&[u8]>| {
        places.push(out.len());
        out.extend(format!("{} 0 obj\n{head}\n", places.len()).as_bytes());
        if let Some(s) = stream {
            out.extend(b"stream\n");
            out.extend(s);
            out.extend(b"\nendstream\n");
        }
        out.extend(b"endobj\n");
    };
    let kids = (0..pages.len())
        .map(|i| format!("{} 0 R", 3 + i * 3))
        .collect::<Vec<_>>()
        .join(" ");
    object("<< /Type /Catalog /Pages 2 0 R >>".into(), None);
    object(
        format!("<< /Type /Pages /Kids [{kids}] /Count {} >>", pages.len()),
        None,
    );
    for (i, leaf) in pages.iter().enumerate() {
        let me = 3 + i * 3;
        let ((w, h), (across, down)) = (leaf.size, leaf.page);
        let fit = (across / f64::from(w)).min(down / f64::from(h));
        let (wide, tall) = (f64::from(w) * fit, f64::from(h) * fit);
        // A table's page is as wide as its picture, within a pixel.
        let (wide, tall) = if across - wide < 1.0 && down - tall < 1.0 {
            leaf.page
        } else {
            (wide, tall)
        };
        object(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R /Resources << /XObject << /P {} 0 R >> >> >>",
                across,
                down,
                me + 1,
                me + 2
            ),
            None,
        );
        let draw = format!(
            "q {wide} 0 0 {tall} {} {} cm /P Do Q",
            (across - wide) / 2.0,
            (down - tall) / 2.0
        );
        object(
            format!("<< /Length {} >>", draw.len()),
            Some(draw.as_bytes()),
        );
        object(
            format!(
                "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /Device{} /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>",
                if leaf.grey { "Gray" } else { "RGB" },
                leaf.jpeg.len()
            ),
            Some(leaf.jpeg),
        );
    }
    let list = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", places.len() + 1).as_bytes());
    for p in &places {
        out.extend(format!("{p:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{list}\n%%EOF\n",
            places.len() + 1
        )
        .as_bytes(),
    );
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_break_at_words_and_long_words_are_cut() {
        let fits = |s: &str| s.chars().count() <= 6;
        assert_eq!(wrap("one two three", fits), ["one", "two", "three"]);
        assert_eq!(wrap("a b c d e", fits), ["a b c", "d e"]);
        assert_eq!(wrap("IMG_20261206.jpg", fits), ["IMG_20", "261206", ".jpg"]);
        assert_eq!(wrap("a\nb", fits), ["a", "b"]);
        assert!(wrap("", fits).is_empty());
    }

    #[test]
    fn every_object_is_where_the_file_says() {
        let leaf = |jpeg| Leaf {
            jpeg,
            size: (10, 10),
            grey: false,
            page: PAGE,
        };
        let out = file(&[leaf(&[1, 2, 3]), leaf(&[4])]);
        let find = |what: &[u8]| out.windows(what.len()).position(|w| w == what).unwrap();
        let xref = find(b"xref\n");
        let lines: Vec<&[u8]> = out[xref..].split(|b| *b == b'\n').collect();
        for n in 1..=8 {
            let at: usize = std::str::from_utf8(&lines[n + 2][..10])
                .unwrap()
                .parse()
                .unwrap();
            assert!(
                out[at..].starts_with(format!("{n} 0 obj").as_bytes()),
                "{n}"
            );
        }
    }

    #[test]
    fn a_picture_keeps_its_shape_on_an_upright_page() {
        // A comment before the frame: 1000 across, 2000 down.
        let mut jpeg = vec![0xFF, 0xD8, 0xFF, 0xFE, 0, 3, 9];
        jpeg.extend([0xFF, 0xC0, 0, 17, 8, 0x07, 0xD0, 0x03, 0xE8, 3]);
        assert_eq!(jpeg_size(&jpeg), Some((1000, 2000, 3)));
        let out = String::from_utf8_lossy(&pictures(&[jpeg]).unwrap()).into_owned();
        assert!(out.contains("/MediaBox [0 0 595 842]"));
        assert!(out.contains("q 421 0 0 842 87 0 cm"));
        assert_eq!(pictures(&[b"%PDF".to_vec()]), None);
    }
}
