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

/// How a column is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Look {
    #[default]
    Plain,
    /// A code people copy.
    Code,
    /// What each row is about; its note goes under it.
    Name,
    /// The number that matters.
    Count,
    Number,
}

impl Look {
    /// Its weight and its size.
    fn font(self) -> (u32, f64) {
        match self {
            Look::Plain => (400, SIZE),
            Look::Code => (500, SIZE),
            Look::Name | Look::Count => (600, 11.0),
            Look::Number => (400, 11.0),
        }
    }
}

/// A list on Wameedh's own page (Figma 1042:342411): the logo on a night band, the headings,
/// the rows, and which page it is.
#[derive(Default)]
pub struct Table {
    pub title: String,
    pub line: String,
    /// Each column's heading and how wide it is beside the others.
    pub heads: Vec<(String, f64)>,
    pub rows: Vec<Vec<String>>,
    pub rtl: bool,
    /// How each column is written; plain for those left out.
    pub looks: Vec<Look>,
    /// A line under each row's name, empty for a row without. None for a list without any.
    pub notes: Vec<String>,
    /// What starts before a row: its number, a title and what goes beside it.
    pub groups: Vec<(usize, String, String)>,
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
    /// Codes are written in this one.
    mono: String,
    rtl: bool,
    /// Frostlight's, whatever the app shows: a page is printed on white.
    ink: String,
    copy: String,
    muted: String,
    light: String,
    raised: String,
    paper: String,
    rule: String,
    /// The band's: night, with its own ink and copy.
    band: [String; 3],
}

impl Pen {
    fn font(&self, weight: u32, size: f64) {
        self.ctx
            .set_font(&format!("{weight} {size}px {}", self.font));
    }

    /// Writes like this column from now on; answers the size.
    fn write(&self, look: Look) -> f64 {
        let (weight, size) = look.font();
        if look == Look::Code {
            self.ctx
                .set_font(&format!("{weight} {size}px {}", self.mono));
        } else {
            self.font(weight, size);
        }
        size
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

    /// A box with round corners, `x` from the side the language starts at.
    fn round(&self, x: f64, y: f64, (w, h): (f64, f64), r: f64) {
        let x = if self.rtl { self.page.0 - x - w } else { x };
        self.ctx.begin_path();
        self.ctx.move_to(x + r, y);
        for (a, b) in [
            ((x + w, y), (x + w, y + h)),
            ((x + w, y + h), (x, y + h)),
            ((x, y + h), (x, y)),
            ((x, y), (x + w, y)),
        ] {
            let _ = self.ctx.arc_to(a.0, a.1, b.0, b.1, r);
        }
        self.ctx.close_path();
    }

    /// A line that ends `x` from the side the language ends at.
    fn text_end(&self, s: &str, x: f64, y: f64) {
        let wide = self.ctx.measure_text(s).map_or(0.0, |m| m.width());
        self.text(s, self.page.0 - x - wide, y);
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

    /// A line to write on, `x` from the side the language starts at.
    fn line_to_sign(&self, x: f64, y: f64, long: f64) {
        let x = if self.rtl { self.page.0 - x - long } else { x };
        self.colour(&self.copy);
        self.ctx.fill_rect(x, y, long, 1.0);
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
    let themed = |theme: &str, names: &[&str]| {
        let e = doc.create_element("span").ok()?;
        e.set_attribute("data-theme", theme).ok()?;
        doc.body()?.append_child(&e).ok()?;
        let styles = win.get_computed_style(&e).ok()??;
        let token = |n: &&str| styles.get_property_value(n).unwrap_or_default();
        let all: Vec<String> = names.iter().map(token).collect();
        e.remove();
        Some(all)
    };
    let day = [
        "--ink",
        "--copy",
        "--muted",
        "--accent",
        "--raised",
        "--plate",
        "--hairline",
    ];
    let [ink, copy, muted, light, raised, paper, rule] = themed("day", &day)?.try_into().ok()?;
    let band = themed("night", &["--page", "--ink", "--copy"])?
        .try_into()
        .ok()?;
    let pen = Pen {
        page,
        canvas,
        ctx,
        mono: format!("\"IBM Plex Mono\", {font}"),
        font,
        rtl,
        ink,
        copy,
        muted,
        light,
        raised,
        paper,
        rule,
        band,
    };
    // A name in the other script may need a font the page hasn't shown yet.
    for weight in [400, 600] {
        let ready = doc
            .fonts()
            .load_with_text(&format!("{weight} {SIZE}px {}", pen.font), "aأ");
        let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
    }
    let ready = doc.fonts().load(&format!("500 {SIZE}px {}", pen.mono));
    let _ = wasm_bindgen_futures::JsFuture::from(ready).await;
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

/// The logo of the language, on the band, and how wide it is beside its height (each file's
/// viewBox).
fn logo(rtl: bool) -> (&'static str, f64) {
    if rtl {
        ("/wordmark/lockup-arabic-ondark.svg", 416.33 / 160.0)
    } else {
        ("/wordmark/lockup-horizontal-ondark.svg", 893.30 / 160.0)
    }
}

const BAND: f64 = 84.0;
const HEADS: f64 = 24.0;
const PHOTO: f64 = 36.0;
/// Above and under what a row says.
const PAD: f64 = 7.0;
/// What a group's title takes, with the room above it.
const TITLE: f64 = 42.0;
/// Where the rows end, over the page's number.
const BOTTOM: f64 = PAGE.1 - 42.0;

/// How tall a line of this size is.
fn tall(size: f64) -> f64 {
    if size == SIZE {
        LINE
    } else {
        (size * 1.4).round()
    }
}

/// What a page says: each group's title and each row, with how far down it starts. A row's
/// height comes with it, the room around it included. A title is never the last of a page.
fn placed(rows: &[f64], groups: &[usize], first: f64, next: f64) -> Vec<Vec<(usize, f64)>> {
    let mut pages = vec![vec![]];
    let mut y = first;
    for (i, h) in rows.iter().enumerate() {
        let title = if groups.contains(&i) { TITLE } else { 0.0 };
        if y + title + h > BOTTOM && pages.last().is_some_and(|p: &Vec<_>| !p.is_empty()) {
            pages.push(vec![]);
            y = next;
        }
        if let Some(p) = pages.last_mut() {
            p.push((i, y + title));
        }
        y += title + h;
    }
    pages
}

/// A row cut in pieces a page can hold: the most lines a cell may have, each piece a row.
fn pieces(cells: Vec<Vec<String>>, most: usize) -> Vec<Vec<Vec<String>>> {
    let n = cells
        .iter()
        .map(|c| c.len().div_ceil(most))
        .max()
        .unwrap_or(1)
        .max(1);
    (0..n)
        .map(|k| {
            cells
                .iter()
                .map(|c| c.iter().skip(k * most).take(most).cloned().collect())
                .collect()
        })
        .collect()
}

/// A row ready to draw.
struct Row {
    cells: Vec<Vec<String>>,
    note: Vec<String>,
    photo: Option<HtmlImageElement>,
    /// The height of what it says.
    tall: f64,
}

/// The whole list; None when the browser can't draw it.
pub async fn table(t: &Table) -> Option<Vec<u8>> {
    let pen = pen(PAGE, t.rtl).await?;
    let look = |k: usize| t.looks.get(k).copied().unwrap_or_default();
    let shares: f64 = t.heads.iter().map(|h| h.1).sum();
    // The headings' strip has round corners: nothing starts against them.
    let start = MARGIN
        + if t.photos.is_empty() {
            10.0
        } else {
            PHOTO + GAP
        };
    let room = PAGE.0 - MARGIN - 10.0 - start - GAP * (t.heads.len().saturating_sub(1)) as f64;
    let mut columns = Vec::new();
    let mut x = start;
    for (_, share) in &t.heads {
        let width = room * share / shares;
        columns.push((x, width));
        x += width + GAP;
    }

    // A long heading (a form's question) takes the lines it needs, up to four.
    pen.font(600, SIZE);
    let titles: Vec<Vec<String>> = t
        .heads
        .iter()
        .zip(&columns)
        .map(|((head, _), (_, width))| {
            let mut lines = wrap(head, |s| pen.fits(s, *width));
            lines.truncate(4);
            lines
        })
        .collect();
    let lines = titles.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let strip = HEADS + (lines - 1) as f64 * LINE;

    let next = MARGIN + strip;
    let most = ((BOTTOM - next - 2.0 * PAD) / tall(11.0)) as usize;
    let mut rows = Vec::new();
    let mut groups = Vec::new();
    for (n, row) in t.rows.iter().enumerate() {
        if let Some((_, title, beside)) = t.groups.iter().find(|g| g.0 == n) {
            groups.push((rows.len(), title, beside));
        }
        let cells: Vec<Vec<String>> = row
            .iter()
            .zip(&columns)
            .enumerate()
            .map(|(k, (c, (_, width)))| {
                pen.write(look(k));
                wrap(c, |s| pen.fits(s, *width))
            })
            .collect();
        pen.font(400, SIZE);
        let under = columns
            .iter()
            .enumerate()
            .find(|(k, _)| look(*k) == Look::Name)
            .zip(t.notes.get(n));
        let mut note = under.map_or(vec![], |((_, (_, w)), s)| wrap(s, |s| pen.fits(s, *w)));
        note.truncate(4);
        let mut photo = match t.photos.get(n) {
            Some(url) => image(url).await,
            None => None,
        };
        for cells in pieces(cells, most) {
            let note = std::mem::take(&mut note);
            let photo = photo.take();
            let said = cells.iter().enumerate().map(|(k, c)| {
                let under = if look(k) == Look::Name { note.len() } else { 0 };
                c.len() as f64 * tall(look(k).font().1) + under as f64 * LINE
            });
            let least = if photo.is_some() { PHOTO } else { LINE };
            let tall = said.fold(least, f64::max);
            rows.push(Row {
                cells,
                note,
                photo,
                tall,
            });
        }
    }

    let heights: Vec<f64> = rows.iter().map(|r| r.tall + 2.0 * PAD).collect();
    let starts: Vec<usize> = groups.iter().map(|g| g.0).collect();
    let first = BAND + 18.0 + strip;
    let plan = placed(&heights, &starts, first, next);
    let mut pages = Vec::new();
    for (p, page) in plan.iter().enumerate() {
        pen.blank();
        if p == 0 {
            band(&pen, &t.title, &t.line).await?;
        }
        let top = if p == 0 { first } else { next };
        heading(&pen, top - strip, strip);
        for (head, (x, _)) in titles.iter().zip(&columns) {
            let mut y = top - strip + (HEADS + SIZE * 0.7) / 2.0;
            for s in head {
                pen.text(s, *x, y);
                y += LINE;
            }
        }
        for (k, (i, y)) in page.iter().enumerate() {
            if let Some((_, title, beside)) = groups.iter().find(|g| g.0 == *i) {
                pen.colour(&pen.light);
                pen.font(600, 13.0);
                pen.text(title, MARGIN, y - 13.0);
                let wide = pen.ctx.measure_text(title).map_or(0.0, |m| m.width());
                pen.colour(&pen.muted);
                pen.font(400, SIZE);
                pen.text(beside, MARGIN + wide + 8.0, y - 13.0);
            } else if k > 0 {
                pen.rule(*y);
            }
            let Row {
                cells,
                note,
                photo,
                tall: high,
            } = &rows[*i];
            let middle = y + PAD + high / 2.0;
            if let Some(img) = photo {
                pen.ctx.save();
                pen.round(MARGIN, middle - PHOTO / 2.0, (PHOTO, PHOTO), 6.0);
                pen.ctx.clip();
                pen.picture(img, MARGIN, middle - PHOTO / 2.0, PHOTO);
                pen.ctx.restore();
            }
            for (k, (cell, (x, _))) in cells.iter().zip(&columns).enumerate() {
                let named = look(k) == Look::Name;
                let under = if named { note.len() } else { 0 };
                let size = pen.write(look(k));
                let high = cell.len() as f64 * tall(size) + under as f64 * LINE;
                let mut y = middle - high / 2.0;
                pen.colour(if look(k) == Look::Code {
                    &pen.copy
                } else {
                    &pen.ink
                });
                for s in cell {
                    pen.text(s, *x, y + stand(size));
                    y += tall(size);
                }
                if named {
                    pen.colour(&pen.copy);
                    pen.font(400, SIZE);
                    for s in note {
                        pen.text(s, *x, y + stand(SIZE));
                        y += LINE;
                    }
                }
            }
        }
        foot(&pen, p + 1, plan.len());
        pages.push(pen.jpeg()?);
    }
    Some(filled(&pages, PAGE))
}

/// Where a line's letters stand, from the top of its box: in the middle.
fn stand(size: f64) -> f64 {
    (tall(size) + size * 0.7) / 2.0
}

/// The strip the headings are on, and the pen ready to write them.
fn heading(pen: &Pen, y: f64, h: f64) {
    pen.colour(&pen.raised);
    pen.round(MARGIN, y, (pen.page.0 - 2.0 * MARGIN, h), 6.0);
    pen.ctx.fill();
    pen.colour(&pen.copy);
    pen.font(600, SIZE);
}

/// The foot of every page: whose it is, and which page.
fn foot(pen: &Pen, page: usize, of: usize) {
    let y = pen.page.1;
    pen.rule(y - 34.0);
    pen.colour(&pen.muted);
    pen.font(400, SIZE);
    pen.text("wameedh.tech", MARGIN, y - 17.0);
    // Its own direction: "1 / 12" in Arabic too.
    let which = format!("\u{2066}{page} / {of}\u{2069}");
    pen.text_end(&which, MARGIN, y - 17.0);
}

/// The top of the first page: the logo, and what it is.
async fn band(pen: &Pen, title: &str, line: &str) -> Option<()> {
    const TALL: f64 = 32.0;
    let [night, ink, copy] = &pen.band;
    pen.colour(night);
    pen.ctx.fill_rect(0.0, 0.0, pen.page.0, BAND);
    let (file, wide) = logo(pen.rtl);
    let img = image(file).await?;
    let x = if pen.rtl {
        pen.page.0 - MARGIN - TALL * wide
    } else {
        MARGIN
    };
    let top = (BAND - TALL) / 2.0;
    pen.ctx
        .draw_image_with_html_image_element_and_dw_and_dh(&img, x, top, TALL * wide, TALL)
        .ok()?;
    let room = pen.page.0 - 2.0 * MARGIN - TALL * wide - 40.0;
    pen.colour(ink);
    pen.font(600, 18.0);
    let whole = pen.fits(title, room);
    if !whole {
        pen.font(600, 13.0);
    }
    let title = wrap(title, |s| pen.fits(s, room));
    let mut y = if whole { 40.0 } else { 28.0 };
    for s in title.iter().take(2) {
        pen.text_end(s, MARGIN, y);
        y += 18.0;
    }
    pen.colour(copy);
    pen.font(400, 10.0);
    if let Some(s) = wrap(line, |s| pen.fits(s, room)).first() {
        pen.text_end(s, MARGIN, y);
    }
    Some(())
}

/// What someone signs when they take things (Figma 1200:211838): a page to a loan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Receipt {
    pub title: String,
    /// The day it is made.
    pub line: String,
    pub who: String,
    /// Who is in the team.
    pub names: String,
    /// "Lent on", and the day.
    pub facts: Vec<(String, String)>,
    pub heads: [String; 3],
    /// The code, the name and how many.
    pub items: Vec<(String, String, u32)>,
    pub signed: String,
    pub rtl: bool,
}

/// Where the borrower signs, and where the items end over it.
const SIGN: f64 = 740.0;
const OVER_SIGN: f64 = SIGN - 48.0;

/// Which rows go on each page and how far down; `first` and `next` are where a page's rows
/// start. The last one always has the place to sign under it.
fn receipt_plan(rows: &[f64], first: f64, next: f64) -> Vec<Vec<f64>> {
    let mut pages = vec![vec![]];
    let mut y = first;
    for (i, h) in rows.iter().enumerate() {
        let most = if i + 1 == rows.len() {
            OVER_SIGN
        } else {
            STANDS.1 - 42.0
        };
        if y + h > most && y > next {
            pages.push(vec![]);
            y = next;
        }
        if let Some(p) = pages.last_mut() {
            p.push(y);
        }
        y += h;
    }
    pages
}

/// Each receipt's pages as pictures, for the screen and for the PDF; None when the browser
/// can't draw them.
pub async fn receipt_pages(all: &[Receipt]) -> Option<Vec<Vec<u8>>> {
    const EDGE: f64 = MARGIN + 10.0;
    const NAME: (f64, f64) = (140.0, 300.0);
    const FACT: (f64, f64) = (132.0, 124.0);
    let pen = pen(STANDS, all.first()?.rtl).await?;
    let room = STANDS.0 - 2.0 * MARGIN;
    let names_of = |r: &Receipt| -> Vec<Vec<String>> {
        pen.write(Look::Name);
        let fits = |l: &str| pen.fits(l, NAME.1);
        r.items.iter().map(|i| wrap(&i.1, fits)).collect()
    };
    let height = |l: &Vec<String>| l.len().max(1) as f64 * tall(11.0) + 21.0;
    // What stands over the items, and where they start; written only the second time.
    let top = |r: &Receipt, draws: bool| {
        let mut y = BAND + 24.0;
        let say = |s: &str, (weight, size): (u32, f64), colour: &str, x: f64, w: f64, y: f64| {
            pen.font(weight, size);
            pen.colour(colour);
            let lines = wrap(s, |l| pen.fits(l, w));
            for (k, l) in lines.iter().enumerate().filter(|_| draws) {
                pen.text(l, x, y + k as f64 * tall(size) + stand(size));
            }
            lines.len() as f64 * tall(size)
        };
        y += say(&r.who, (600, 20.0), &pen.ink, MARGIN, room, y) + 2.0;
        y += say(&r.names, (400, 10.0), &pen.copy, MARGIN, room, y) + 18.0;
        let mut deep = 0.0_f64;
        for (k, (what, value)) in r.facts.iter().enumerate() {
            let x = MARGIN + k as f64 * FACT.0;
            say(what, (400, SIZE), &pen.copy, x, FACT.1, y);
            deep = deep.max(say(value, (600, 11.0), &pen.ink, x, FACT.1, y + 14.0));
        }
        y + 14.0 + deep + 23.0 + HEADS
    };
    let next = MARGIN + HEADS;
    let laid: Vec<_> = all
        .iter()
        .map(|r| {
            let names = names_of(r);
            let rows: Vec<f64> = names.iter().map(height).collect();
            let plan = receipt_plan(&rows, top(r, false), next);
            (r, names, plan)
        })
        .collect();
    let total = laid.iter().map(|l| l.2.len()).sum();
    let mut pages = Vec::new();
    for (r, names, plan) in &laid {
        let mut rows = r.items.iter().zip(names);
        for (p, page) in plan.iter().enumerate() {
            pen.blank();
            let start = if p == 0 {
                band(&pen, &r.title, &r.line).await?;
                top(r, true)
            } else {
                next
            };
            heading(&pen, start - HEADS, HEADS);
            let y = start - HEADS + (HEADS + SIZE * 0.7) / 2.0;
            pen.text(&r.heads[0], EDGE, y);
            pen.text(&r.heads[1], NAME.0, y);
            pen.text_end(&r.heads[2], EDGE, y);
            for (k, y) in page.iter().enumerate() {
                let Some(((code, _, n), name)) = rows.next() else {
                    break;
                };
                if k > 0 {
                    pen.rule(*y);
                }
                pen.write(Look::Code);
                pen.colour(&pen.copy);
                let middle = (tall(11.0) - tall(SIZE)) / 2.0;
                pen.text(code, EDGE, y + 10.5 + middle + stand(SIZE));
                pen.write(Look::Name);
                pen.colour(&pen.ink);
                for (k, l) in name.iter().enumerate() {
                    pen.text(l, NAME.0, y + 10.5 + k as f64 * tall(11.0) + stand(11.0));
                }
                pen.text_end(&n.to_string(), EDGE, y + 10.5 + stand(11.0));
            }
            if p + 1 == plan.len() {
                pen.line_to_sign(MARGIN, SIGN, 220.0);
                pen.colour(&pen.copy);
                pen.font(400, SIZE);
                pen.text(&r.signed, MARGIN, SIGN + 8.0 + stand(SIZE));
            }
            foot(&pen, pages.len() + 1, total);
            pages.push(pen.jpeg()?);
        }
    }
    Some(pages)
}

/// Pages that stand, as one PDF.
pub fn receipts(pages: &[Vec<u8>]) -> Vec<u8> {
    filled(pages, STANDS)
}

/// What a page of text is made of.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Para {
    Head(String),
    Small(String),
    Text(String),
    /// A paragraph all in bold.
    Strong(String),
    /// "1." or "\u{2022}", and what it says.
    Item(String, String),
    /// Cells; the first row is the heads.
    Rows(Vec<Vec<String>>),
}

/// Something written, a meeting with its report (P7.14): the band, the facts, then the text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Written {
    pub title: String,
    pub line: String,
    pub facts: Vec<(String, String)>,
    pub text: Vec<Para>,
    pub rtl: bool,
}

/// Its pages, as pictures.
pub async fn written_pages(w: &Written) -> Option<Vec<Vec<u8>>> {
    /// One line on the page: where it goes, how it is written and what it says.
    struct Line {
        page: usize,
        y: f64,
        x: f64,
        font: (u32, f64),
        quiet: bool,
        says: String,
    }
    const FACT: f64 = 96.0;
    const MARK: f64 = 20.0;
    let pen = pen(STANDS, w.rtl).await?;
    let room = STANDS.0 - 2.0 * MARGIN;
    let last = STANDS.1 - 42.0;
    let mut lines: Vec<Line> = Vec::new();
    let mut at = (0_usize, BAND + 24.0);
    // A stretch of text from `x`, as many lines as it takes; the page turns when it is full.
    let write = |lines: &mut Vec<Line>,
                 at: &mut (usize, f64),
                 mark: Option<&str>,
                 (x, wide): (f64, f64),
                 font: (u32, f64),
                 quiet: bool,
                 says: &str| {
        pen.font(font.0, font.1);
        for (k, l) in wrap(says, |l| pen.fits(l, wide)).into_iter().enumerate() {
            if at.1 + tall(font.1) > last {
                *at = (at.0 + 1, MARGIN);
            }
            let one = |x: f64, font, says: String| Line {
                page: at.0,
                y: at.1,
                x,
                font,
                quiet,
                says,
            };
            if let Some(m) = mark.filter(|_| k == 0) {
                lines.push(one(MARGIN, font, m.to_string()));
            }
            lines.push(one(x, font, l));
            at.1 += tall(font.1);
        }
    };
    for (what, value) in &w.facts {
        let (top, page) = (at.1, at.0);
        write(
            &mut lines,
            &mut at,
            None,
            (MARGIN + FACT, room - FACT),
            (400, 11.0),
            false,
            value,
        );
        lines.push(Line {
            page,
            y: top,
            x: MARGIN,
            font: (400, 11.0),
            quiet: true,
            says: what.clone(),
        });
        at.1 += 4.0;
    }
    for p in &w.text {
        let whole = (MARGIN, room);
        match p {
            Para::Head(s) => {
                at.1 += 14.0;
                // Never the last line of a page.
                if at.1 + 60.0 > last {
                    at = (at.0 + 1, MARGIN);
                }
                write(&mut lines, &mut at, None, whole, (600, 14.0), false, s);
                at.1 += 4.0;
            }
            Para::Small(s) => {
                write(&mut lines, &mut at, None, whole, (400, 9.0), true, s);
                at.1 += 6.0;
            }
            Para::Text(s) => {
                write(&mut lines, &mut at, None, whole, (400, 11.0), false, s);
                at.1 += 6.0;
            }
            Para::Strong(s) => {
                write(&mut lines, &mut at, None, whole, (600, 11.0), false, s);
                at.1 += 6.0;
            }
            Para::Item(mark, s) => {
                let to = (MARGIN + MARK, room - MARK);
                write(&mut lines, &mut at, Some(mark), to, (400, 11.0), false, s);
                at.1 += 4.0;
            }
            Para::Rows(rows) => {
                let wide = room / rows.first().map_or(1, Vec::len).max(1) as f64;
                for (k, row) in rows.iter().enumerate() {
                    let font = (if k == 0 { 600 } else { 400 }, 10.0);
                    pen.font(font.0, font.1);
                    let deep = row
                        .iter()
                        .map(|c| wrap(c, |l| pen.fits(l, wide - GAP)).len())
                        .max()
                        .unwrap_or(1) as f64;
                    if at.1 + deep * tall(font.1) > last {
                        at = (at.0 + 1, MARGIN);
                    }
                    let start = at;
                    for (c, cell) in row.iter().enumerate() {
                        let mut here = start;
                        let to = (MARGIN + c as f64 * wide, wide - GAP);
                        write(&mut lines, &mut here, None, to, font, false, cell);
                    }
                    at = (start.0, start.1 + deep * tall(font.1) + 6.0);
                }
                at.1 += 4.0;
            }
        }
    }
    let total = at.0.max(lines.iter().map(|l| l.page).max().unwrap_or(0)) + 1;
    let mut pages = Vec::new();
    for page in 0..total {
        pen.blank();
        if page == 0 {
            band(&pen, &w.title, &w.line).await?;
        }
        for l in lines.iter().filter(|l| l.page == page) {
            pen.font(l.font.0, l.font.1);
            pen.colour(if l.quiet { &pen.copy } else { &pen.ink });
            pen.text(&l.says, l.x, l.y + stand(l.font.1));
        }
        foot(&pen, page + 1, total);
        pages.push(pen.jpeg()?);
    }
    Some(pages)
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

/// The pages drawn here as one PDF: each picture fills its page.
fn filled(pages: &[Vec<u8>], page: (f64, f64)) -> Vec<u8> {
    let size = ((page.0 * SHARP) as u32, (page.1 * SHARP) as u32);
    let leaves: Vec<_> = pages
        .iter()
        .map(|jpeg| Leaf {
            jpeg,
            size,
            grey: false,
            page,
        })
        .collect();
    file(&leaves)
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
    fn a_title_goes_with_its_first_row() {
        // Two rows fit under the second one's title only on the next page.
        let rows = [200.0, 200.0, 60.0];
        let pages = placed(&rows, &[0, 2], 126.0, 60.0);
        assert_eq!(
            pages,
            [vec![(0, 168.0)], vec![(1, 60.0), (2, 260.0 + TITLE)]]
        );
        assert_eq!(placed(&[], &[], 126.0, 60.0).len(), 1);
        // One taller than any page still goes on one.
        assert_eq!(placed(&[900.0], &[], 126.0, 60.0).len(), 1);
    }

    #[test]
    fn the_last_item_of_a_receipt_has_the_place_to_sign_under_it() {
        assert_eq!(
            receipt_plan(&[36.0; 3], 246.0, 60.0),
            [[246.0, 282.0, 318.0]]
        );
        // Room for them all, but not for them and a signature: the last goes with it.
        let plan = receipt_plan(&[36.0; 14], 246.0, 60.0);
        assert_eq!((plan.len(), plan[0].len(), &plan[1]), (2, 13, &vec![60.0]));
        assert_eq!(receipt_plan(&[], 246.0, 60.0).len(), 1);
    }

    #[test]
    fn a_long_row_is_cut_in_pieces() {
        let line = |s: &str| s.to_string();
        let cells = vec![vec![line("a")], vec![line("1"), line("2"), line("3")]];
        let cut = pieces(cells, 2);
        assert_eq!(cut.len(), 2);
        assert_eq!(cut[1], [vec![], vec![line("3")]]);
        assert_eq!(pieces(vec![vec![], vec![]], 2).len(), 1);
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
