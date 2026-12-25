//! The certificate as it is printed (P4.01, P4.06): the uploaded page, or the standard one,
//! with the name, the texts, the QR and the pictures placed on it. Drawn by Typst, so a PDF
//! stays a PDF, Arabic is shaped, and the fonts travel inside the file. The app draws the same
//! zones while they are placed (`crates/ui/src/screens/certificate_sheet.rs`): what changes
//! here changes there.
//!
//! Everything is in points: the A4 page is 842 by 595.

use std::sync::OnceLock;

use serde::Deserialize;
use typst::diag::{FileError, FileResult};
use typst::foundations::{Bytes, Datetime, Duration};
use typst::syntax::{FileId, RootedPath, Source, VirtualPath, VirtualRoot};
use typst::text::{Font, FontBook, FontStyle};
use typst::utils::LazyHash;
use typst::{Library, LibraryExt, World};
use typst_layout::PagedDocument;

mod sheet;

/// The standard certificate's zones (R42), the ones the app shows too.
pub const STANDARD: &str = include_str!("../standard.json");

/// Why a file or a certificate can't be drawn.
#[derive(Debug, PartialEq)]
pub struct CantDraw;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Pdf,
    Png,
    Jpg,
    Svg,
}

impl Kind {
    pub fn of(mime: &str) -> Option<Self> {
        Some(match mime {
            "application/pdf" => Kind::Pdf,
            "image/png" => Kind::Png,
            "image/jpeg" => Kind::Jpg,
            "image/svg+xml" => Kind::Svg,
            _ => return None,
        })
    }

    pub fn ending(self) -> &'static str {
        match self {
            Kind::Pdf => "pdf",
            Kind::Png => "png",
            Kind::Jpg => "jpg",
            Kind::Svg => "svg",
        }
    }
}

/// A picture or a page, as it was uploaded.
#[derive(Clone)]
pub struct Picture {
    pub kind: Kind,
    pub bytes: Vec<u8>,
}

/// The uploaded page. One that isn't A4 is whole inside it, `paper` around it.
#[derive(Clone)]
pub struct Page {
    pub picture: Picture,
    pub fitted: bool,
    pub paper: Option<String>,
}

#[derive(Clone, Deserialize)]
pub struct Layout {
    pub zones: Vec<Zone>,
}

#[derive(Clone, Deserialize)]
pub struct Zone {
    pub id: String,
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    #[serde(default = "plex")]
    pub font: String,
    #[serde(default = "regular")]
    pub weight: u16,
    #[serde(default)]
    pub italic: bool,
    #[serde(default = "eighteen")]
    pub size: f64,
    #[serde(default = "ink")]
    pub colour: String,
    #[serde(default)]
    pub align: String,
    /// A long name: "two" lines, "shrink", or "both".
    #[serde(default)]
    pub long: String,
    /// The space between lines, in percent of the size.
    #[serde(default = "leading")]
    pub leading: f64,
    #[serde(default = "smallest")]
    pub smallest: f64,
    /// Between letters, in percent of the size.
    #[serde(default)]
    pub spacing: f64,
    /// Room kept inside the zone, around its words.
    #[serde(default = "inset")]
    pub inset: f64,
    /// Moves down when the name takes a second line (the standard one's).
    #[serde(default)]
    pub follows: bool,
    #[serde(default)]
    pub runs: Vec<Run>,
    /// An image zone's picture.
    #[serde(default)]
    pub file: String,
}

/// Words of one look; what it doesn't say is the zone's.
#[derive(Clone, Deserialize)]
pub struct Run {
    pub text: String,
    pub font: Option<String>,
    pub size: Option<f64>,
    pub colour: Option<String>,
    pub spacing: Option<f64>,
    #[serde(default)]
    pub bold: bool,
    #[serde(default)]
    pub italic: bool,
    #[serde(default)]
    pub underline: bool,
}

fn plex() -> String {
    "plex_sans".into()
}
fn ink() -> String {
    "#0B1422".into()
}
fn regular() -> u16 {
    400
}
fn eighteen() -> f64 {
    18.0
}
fn leading() -> f64 {
    130.0
}
fn smallest() -> f64 {
    12.0
}
fn inset() -> f64 {
    4.0
}

/// What the fields become on one person's certificate.
#[derive(Clone, Default)]
pub struct Words {
    pub name: String,
    pub first_name: String,
    pub workshop: String,
    pub month: String,
    pub role: String,
    pub team: String,
    pub president: String,
    /// Under the QR, as people type it on the check page.
    pub code: String,
    /// What the QR opens.
    pub link: String,
}

pub struct Certificate {
    /// None: the standard one.
    pub page: Option<Page>,
    pub layout: Layout,
    pub words: Words,
    /// Uploaded fonts by the id a zone names, with their family.
    pub fonts: Vec<(String, Uploaded)>,
    pub images: Vec<(String, Picture)>,
}

/// An uploaded font, read once.
#[derive(Clone)]
pub struct Uploaded {
    pub family: String,
    pub weight: u16,
    pub italic: bool,
    font: Font,
}

/// A TTF, OTF, WOFF or WOFF2: its family, how heavy it is and whether it leans, as the file
/// itself says.
pub fn read_font(bytes: &[u8]) -> Result<Uploaded, CantDraw> {
    let plain = match bytes.get(..4) {
        Some(b"wOFF") => wuff::decompress_woff1(bytes).map_err(|_| CantDraw)?,
        Some(b"wOF2") => wuff::decompress_woff2(bytes).map_err(|_| CantDraw)?,
        _ => bytes.to_vec(),
    };
    let font = Font::new(Bytes::new(plain), 0).ok_or(CantDraw)?;
    let info = font.info();
    Ok(Uploaded {
        family: family_of(&font),
        weight: info.variant.weight.to_number(),
        italic: info.variant.style != FontStyle::Normal,
        font,
    })
}

/// The family a style belongs to. Some files, Plex's too, only have the style's own name
/// ("IBM Plex Sans SmBld"), which would make each style a family.
fn family_of(font: &Font) -> String {
    let said = ttf_parser::Face::parse(font.data(), 0).ok().and_then(|f| {
        f.names()
            .into_iter()
            .filter(|n| n.name_id == ttf_parser::name_id::TYPOGRAPHIC_FAMILY)
            .find_map(|n| n.to_string())
    });
    let mut name = said.unwrap_or_else(|| font.info().family.as_str().to_string());
    while let Some((family, style)) = name.rsplit_once(' ') {
        let style = style.to_ascii_lowercase();
        if family.is_empty()
            || ![
                "thin", "extlt", "light", "text", "medm", "medium", "smbld", "semibold", "bold",
                "italic",
            ]
            .contains(&style.as_str())
        {
            break;
        }
        name = family.to_string();
    }
    name
}

/// The app's own fonts, always there.
fn bundled() -> &'static [Font] {
    static FONTS: OnceLock<Vec<Font>> = OnceLock::new();
    FONTS.get_or_init(|| {
        macro_rules! files {
            ($($name:literal),* $(,)?) => {
                [$(include_bytes!(concat!("../fonts/IBMPlex", $name, ".woff2")).as_slice()),*]
            };
        }
        files![
            "Sans-Regular",
            "Sans-Medium",
            "Sans-SemiBold",
            "Sans-Italic",
            "Sans-MediumItalic",
            "Sans-SemiBoldItalic",
            "SansArabic-Regular",
            "SansArabic-Medium",
            "SansArabic-SemiBold",
            "Mono-Regular",
            "Mono-Medium",
        ]
        .into_iter()
        .filter_map(|b| read_font(b).ok().map(|f| f.font))
        .collect()
    })
}

struct Desk {
    library: LazyHash<Library>,
    book: LazyHash<FontBook>,
    fonts: Vec<Font>,
    main: Source,
    files: Vec<(FileId, Bytes)>,
}

impl World for Desk {
    fn library(&self) -> &LazyHash<Library> {
        &self.library
    }
    fn book(&self) -> &LazyHash<FontBook> {
        &self.book
    }
    fn main(&self) -> FileId {
        self.main.id()
    }
    fn source(&self, id: FileId) -> FileResult<Source> {
        if id == self.main.id() {
            Ok(self.main.clone())
        } else {
            Err(FileError::AccessDenied)
        }
    }
    fn file(&self, id: FileId) -> FileResult<Bytes> {
        self.files
            .iter()
            .find(|(f, _)| *f == id)
            .map(|(_, b)| b.clone())
            .ok_or(FileError::AccessDenied)
    }
    fn font(&self, index: usize) -> Option<Font> {
        self.fonts.get(index).cloned()
    }
    fn today(&self, _: Option<Duration>) -> Option<Datetime> {
        None
    }
}

/// Lays `text` out with these files beside it.
fn lay_out(
    text: String,
    files: Vec<(String, Vec<u8>)>,
    uploaded: &[Font],
) -> Result<PagedDocument, CantDraw> {
    let fonts: Vec<Font> = uploaded.iter().chain(bundled()).cloned().collect();
    let at = |name: &str| {
        VirtualPath::new(name)
            .map(|p| RootedPath::new(VirtualRoot::Project, p).intern())
            .map_err(|_| CantDraw)
    };
    let desk = Desk {
        library: LazyHash::new(Library::default()),
        book: LazyHash::new(FontBook::from_infos(fonts.iter().map(|f| {
            let mut info = f.info().clone();
            info.family = family_of(f);
            info
        }))),
        fonts,
        main: Source::new(at("main.typ")?, text),
        files: files
            .into_iter()
            .map(|(name, bytes)| Ok((at(&name)?, Bytes::new(bytes))))
            .collect::<Result<_, CantDraw>>()?,
    };
    let laid = typst::compile::<PagedDocument>(&desk).output;
    // A server that stays up would otherwise keep every certificate it drew.
    typst::comemo::evict(0);
    let doc = laid.map_err(|e| {
        #[cfg(test)]
        eprintln!("{e:?}");
        let _ = e;
        CantDraw
    })?;
    if doc.pages().is_empty() {
        return Err(CantDraw);
    }
    Ok(doc)
}

/// The first page as RGB, `wide` pixels wide.
fn rgb(doc: &PagedDocument, wide: u32) -> Result<image::RgbImage, CantDraw> {
    let page = &doc.pages()[0];
    let how = typst_render::RenderOptions {
        pixel_per_pt: (f64::from(wide) / page.frame.width().to_pt().max(1.0)).into(),
        ..Default::default()
    };
    let map = typst_render::render(page, &how);
    // The page is opaque, so its colours need no undoing of transparency.
    let plain = map
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .flat_map(|p| [p[0], p[1], p[2]]);
    image::RgbImage::from_raw(map.width(), map.height(), plain.collect()).ok_or(CantDraw)
}

fn jpeg(img: &image::RgbImage) -> Result<Vec<u8>, CantDraw> {
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88)
        .encode_image(img)
        .map_err(|_| CantDraw)?;
    Ok(out)
}

/// How large a page is, in pixels: its own, or at 300 to the inch for a PDF or an SVG.
/// A PDF's first page is the certificate.
pub fn size_of(picture: &Picture) -> Result<(u32, u32), CantDraw> {
    let (w, h) = read_size(picture)?;
    // A strip would be drawn as wide as a page, and be endless.
    if w == 0 || h == 0 || w.max(h) / w.min(h) > 20 {
        return Err(CantDraw);
    }
    Ok((w, h))
}

fn read_size(picture: &Picture) -> Result<(u32, u32), CantDraw> {
    if matches!(picture.kind, Kind::Png | Kind::Jpg) {
        let read = image::ImageReader::new(std::io::Cursor::new(&picture.bytes))
            .with_guessed_format()
            .map_err(|_| CantDraw)?;
        let right = match read.format() {
            Some(image::ImageFormat::Png) => Kind::Png,
            Some(image::ImageFormat::Jpeg) => Kind::Jpg,
            _ => return Err(CantDraw),
        };
        if right != picture.kind {
            return Err(CantDraw);
        }
        return read.into_dimensions().map_err(|_| CantDraw);
    }
    let name = format!("page.{}", picture.kind.ending());
    let doc = lay_out(
        format!("#set page(width: auto, height: auto, margin: 0pt)\n#image(\"{name}\")"),
        vec![(name, picture.bytes.clone())],
        &[],
    )?;
    let frame = &doc.pages()[0].frame;
    let pixels = |v: f64| (v * 300.0 / 72.0).round().max(1.0) as u32;
    Ok((
        pixels(frame.width().to_pt()),
        pixels(frame.height().to_pt()),
    ))
}

/// A4 landscape, within a hundredth: some programs round the page to whole pixels.
pub fn is_a4(width: u32, height: u32) -> bool {
    let ratio = f64::from(width) / f64::from(height.max(1));
    (ratio / std::f64::consts::SQRT_2 - 1.0).abs() < 0.01
}

/// The colour around a page that isn't A4: what most of its own edge is, so a dark design
/// doesn't stand between white bars.
pub fn edge_colour(picture: &Picture) -> Result<String, CantDraw> {
    let name = format!("page.{}", picture.kind.ending());
    let doc = lay_out(
        format!(
            "#set page(width: 200pt, height: auto, margin: 0pt, fill: white)\n#image(\"{name}\", width: 200pt)"
        ),
        vec![(name, picture.bytes.clone())],
        &[],
    )?;
    let img = rgb(&doc, 200)?;
    let (w, h) = (img.width(), img.height());
    let edge = (0..w)
        .flat_map(|x| [(x, 1.min(h - 1)), (x, h.saturating_sub(2))])
        .chain((0..h).flat_map(|y| [(1.min(w - 1), y), (w.saturating_sub(2), y)]));
    let mut seen = std::collections::HashMap::<[u8; 3], (usize, [u8; 3])>::new();
    for (x, y) in edge {
        let c = img.get_pixel(x, y).0;
        let near = seen.entry(c.map(|v| v / 16)).or_insert((0, c));
        near.0 += 1;
    }
    let [r, g, b] = seen
        .into_values()
        .max_by_key(|(n, c)| (*n, *c))
        .map_or([255; 3], |(_, c)| c);
    Ok(format!("#{r:02x}{g:02x}{b:02x}"))
}

/// The page alone, as the app shows it under the zones: a JPEG `wide` pixels wide.
pub fn page_picture(page: &Page, wide: u32) -> Result<Vec<u8>, CantDraw> {
    let (text, files) = sheet::page(Some(page));
    jpeg(&rgb(&lay_out(text, files, &[])?, wide)?)
}

/// An image zone's picture for the app: as a JPEG or, when it is see-through, a PNG.
pub fn small_picture(picture: &Picture, wide: u32) -> Result<(Vec<u8>, &'static str), CantDraw> {
    size_of(picture)?;
    let name = format!("image.{}", picture.kind.ending());
    let doc = lay_out(
        format!(
            "#set page(width: auto, height: auto, margin: 0pt, fill: none)\n#image(\"{name}\", width: 400pt)"
        ),
        vec![(name, picture.bytes.clone())],
        &[],
    )?;
    let how = typst_render::RenderOptions {
        pixel_per_pt: (f64::from(wide) / 400.0).into(),
        ..Default::default()
    };
    let map = typst_render::render(&doc.pages()[0], &how);
    if map.pixels().iter().all(|p| p.alpha() == 255) {
        return Ok((jpeg(&rgb(&doc, wide)?)?, "image/jpeg"));
    }
    Ok((map.encode_png().map_err(|_| CantDraw)?, "image/png"))
}

impl Certificate {
    fn doc(&self) -> Result<PagedDocument, CantDraw> {
        let (text, files) = sheet::sheet(self)?;
        let fonts: Vec<Font> = self.fonts.iter().map(|(_, f)| f.font.clone()).collect();
        lay_out(text, files, &fonts)
    }

    pub fn pdf(&self) -> Result<Vec<u8>, CantDraw> {
        typst_pdf::pdf(&self.doc()?, &typst_pdf::PdfOptions::default()).map_err(|_| CantDraw)
    }

    /// A JPEG `wide` pixels wide.
    pub fn picture(&self, wide: u32) -> Result<Vec<u8>, CantDraw> {
        jpeg(&rgb(&self.doc()?, wide)?)
    }
}

#[cfg(test)]
mod tests;
