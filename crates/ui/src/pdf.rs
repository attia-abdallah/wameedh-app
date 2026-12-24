//! A list as a PDF, made on the device. Each page is drawn by the browser and kept as a
//! picture, so Arabic joins and runs from the right exactly as in the app, on every platform.

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

/// A4 lying down, in points; a receipt stands.
const PAGE: (f64, f64) = (842.0, 595.0);
const STANDS: (f64, f64) = (595.0, 842.0);
const MARGIN: f64 = 36.0;
const LINE: f64 = 13.0;
const SIZE: f64 = 9.0;
/// Between two columns.
const GAP: f64 = 12.0;
/// Pixels in a point: sharp when printed.
const SHARP: f64 = 2.5;

#[derive(Default)]
pub struct Table {
    pub title: String,
    pub line: String,
    /// Each column's heading and how wide it is beside the others.
    pub heads: Vec<(String, f64)>,
    pub rows: Vec<Vec<String>>,
    pub rtl: bool,
    /// The club's logo above the title.
    pub logo: bool,
    /// A picture before each row, by its address; empty for a row without. None for a list
    /// that has no pictures at all.
    pub photos: Vec<String>,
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
    page: (f64, f64),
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

    /// Fills a box with the middle of a picture, `x` from the side the language starts at.
    fn picture(&self, img: &HtmlImageElement, x: f64, y: f64, side: f64) {
        let (w, h) = (img.natural_width() as f64, img.natural_height() as f64);
        let cut = w.min(h);
        let x = if self.rtl { self.page.0 - x - side } else { x };
        let _ = self
            .ctx
            .draw_image_with_html_image_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
                img,
                (w - cut) / 2.0,
                (h - cut) / 2.0,
                cut,
                cut,
                x,
                y,
                side,
                side,
            );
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
        let x = if self.rtl { self.page.0 - x } else { x };
        let _ = self.ctx.fill_text(s, x, y);
    }

    fn rule(&self, y: f64) {
        self.colour(&self.rule);
        self.ctx
            .fill_rect(MARGIN, y, self.page.0 - 2.0 * MARGIN, 0.5);
        self.colour(&self.ink);
    }

    /// One of its own length, `x` from the side the language starts at.
    fn rule_from(&self, x: f64, y: f64, long: f64) {
        let x = if self.rtl { self.page.0 - x - long } else { x };
        self.colour(&self.rule);
        self.ctx.fill_rect(x, y, long, 0.5);
        self.colour(&self.ink);
    }

    fn blank(&self) {
        self.colour(&self.paper);
        self.ctx.fill_rect(0.0, 0.0, self.page.0, self.page.1);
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

/// A blank page to draw on; None when the browser can't.
async fn pen(page: (f64, f64), rtl: bool) -> Option<Pen> {
    let win = web_sys::window()?;
    let doc = win.document()?;
    let canvas: HtmlCanvasElement = doc.create_element("canvas").ok()?.dyn_into().ok()?;
    let (w, h) = ((page.0 * SHARP) as u32, (page.1 * SHARP) as u32);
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
        page,
        canvas,
        ctx,
        font,
        rtl,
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
    Some(pen)
}

/// A picture ready to draw; None when it can't be had.
async fn image(url: &str) -> Option<HtmlImageElement> {
    if url.is_empty() {
        return None;
    }
    let img = HtmlImageElement::new().ok()?;
    img.set_src(url);
    wasm_bindgen_futures::JsFuture::from(img.decode())
        .await
        .ok()?;
    Some(img)
}

/// The logo of the language, on white, and how wide it is beside its height (each file's
/// viewBox).
fn logo(rtl: bool) -> (&'static str, f64) {
    if rtl {
        ("/wordmark/lockup-arabic-onlight.svg", 416.33 / 160.0)
    } else {
        ("/wordmark/lockup-horizontal-onlight.svg", 893.30 / 160.0)
    }
}

/// The whole list; None when the browser can't draw it.
pub async fn table(t: &Table) -> Option<Vec<u8>> {
    let pen = pen(PAGE, t.rtl).await?;
    let shares: f64 = t.heads.iter().map(|h| h.1).sum();
    const PHOTO: f64 = 32.0;
    let start = if t.photos.is_empty() {
        MARGIN
    } else {
        MARGIN + PHOTO + GAP
    };
    let room = PAGE.0 - MARGIN - start - GAP * (t.heads.len().saturating_sub(1)) as f64;
    let mut columns = Vec::new();
    let mut x = start;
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
    let mut top_of = MARGIN;
    if t.logo {
        const TALL: f64 = 26.0;
        let (file, wide) = logo(t.rtl);
        let img = image(file).await?;
        let x = if t.rtl {
            PAGE.0 - MARGIN - TALL * wide
        } else {
            MARGIN
        };
        pen.ctx
            .draw_image_with_html_image_element_and_dw_and_dh(&img, x, MARGIN, TALL * wide, TALL)
            .ok()?;
        top_of += TALL + 14.0;
    }
    pen.font(600, 16.0);
    pen.text(&t.title, MARGIN, top_of + 14.0);
    pen.font(400, SIZE);
    pen.text(&t.line, MARGIN, top_of + 30.0);
    let mut y = heads(top_of + 44.0);
    let top = MARGIN + LINE + 8.0;
    let number = |n: usize| pen.text(&n.to_string(), MARGIN, PAGE.1 - MARGIN + 4.0);

    for (n, row) in t.rows.iter().enumerate() {
        let photo = match t.photos.get(n) {
            Some(url) => image(url).await,
            None => None,
        };
        let cells: Vec<Vec<String>> = row
            .iter()
            .zip(&columns)
            .map(|(c, (_, width))| wrap(c, |s| pen.fits(s, *width)))
            .collect();
        let lines = cells.iter().map(Vec::len).max().unwrap_or(0).max(1);
        let least = if photo.is_some() { PHOTO } else { 0.0 };
        let tall = (lines as f64 * LINE).max(least);
        // A row stays in one piece, unless a page can't hold it.
        let mut fresh = y + tall > bottom && tall <= bottom - top;
        // Where the row starts, once its page is known.
        let mut from = y;
        for i in 0..lines {
            if fresh || y + LINE > bottom {
                number(pages.len() + 1);
                pages.push(pen.jpeg()?);
                pen.blank();
                y = heads(MARGIN);
                fresh = false;
                from = y;
            }
            if i == 0
                && let Some(img) = &photo
            {
                pen.picture(img, MARGIN, y, PHOTO);
            }
            for (cell, (x, _)) in cells.iter().zip(&columns) {
                if let Some(s) = cell.get(i) {
                    pen.text(s, *x, y + SIZE);
                }
            }
            y += LINE;
        }
        y = y.max(from + least);
        pen.rule(y + 2.0);
        y += 7.0;
    }
    number(pages.len() + 1);
    pages.push(pen.jpeg()?);
    Some(file(&pages, PAGE))
}

/// What someone signs when they take things: a page to a loan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub club: String,
    pub title: String,
    pub who: String,
    pub line: String,
    /// The code, the name and how many.
    pub items: Vec<(String, String, u32)>,
    pub signed: String,
    pub rtl: bool,
}

/// The receipts as one PDF; None when the browser can't draw it.
pub async fn receipts(all: &[Receipt]) -> Option<Vec<u8>> {
    const EDGE: f64 = 56.0;
    let pen = pen(STANDS, all.first()?.rtl).await?;
    let room = STANDS.0 - 2.0 * EDGE;
    let mut pages = Vec::new();
    for r in all {
        pen.blank();
        let mut y = EDGE + 10.0;
        // Each line in its size, then down by what it takes.
        let say = |s: &str, weight: u32, size: f64, y: &mut f64| {
            pen.font(weight, size);
            for l in wrap(s, |l| pen.fits(l, room)) {
                pen.text(&l, EDGE, *y);
                *y += size * 1.5;
            }
        };
        say(&r.club, 400, 10.0, &mut y);
        y += 14.0;
        say(&r.title, 600, 20.0, &mut y);
        say(&r.who, 400, 12.0, &mut y);
        say(&r.line, 400, 10.0, &mut y);
        y += 16.0;
        for (code, name, n) in &r.items {
            if y > STANDS.1 - EDGE - 90.0 {
                pages.push(pen.jpeg()?);
                pen.blank();
                y = EDGE + 10.0;
            }
            pen.font(400, 10.0);
            pen.text(code, EDGE, y);
            pen.font(400, 12.0);
            pen.text(&n.to_string(), STANDS.0 - EDGE - 28.0, y);
            for l in wrap(name, |l| pen.fits(l, room - 120.0)) {
                pen.text(&l, EDGE + 76.0, y);
                y += 18.0;
            }
            pen.rule_from(EDGE, y - 8.0, room);
            y += 8.0;
        }
        // Where to sign stands at the foot, with room above it.
        let foot = (y + 90.0).max(STANDS.1 - EDGE - 40.0);
        pen.rule_from(EDGE, foot, 220.0);
        pen.font(400, 10.0);
        pen.text(&r.signed, EDGE, foot + 16.0);
        pages.push(pen.jpeg()?);
    }
    Some(file(&pages, STANDS))
}

/// The pages as one PDF, each a picture that fills its page.
fn file(pages: &[Vec<u8>], page: (f64, f64)) -> Vec<u8> {
    let (w, h) = ((page.0 * SHARP) as u32, (page.1 * SHARP) as u32);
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
    for (i, jpeg) in pages.iter().enumerate() {
        let me = 3 + i * 3;
        object(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents {} 0 R /Resources << /XObject << /P {} 0 R >> >> >>",
                page.0,
                page.1,
                me + 1,
                me + 2
            ),
            None,
        );
        let draw = format!("q {} 0 0 {} 0 0 cm /P Do Q", page.0, page.1);
        object(
            format!("<< /Length {} >>", draw.len()),
            Some(draw.as_bytes()),
        );
        object(
            format!(
                "<< /Type /XObject /Subtype /Image /Width {w} /Height {h} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode /Length {} >>",
                jpeg.len()
            ),
            Some(jpeg),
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
        let out = file(&[vec![1, 2, 3], vec![4]], PAGE);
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
}
