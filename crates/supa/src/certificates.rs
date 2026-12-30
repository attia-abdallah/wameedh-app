//! Certificate designs (P4.01, P4.10): an uploaded page and the zones placed on it. The
//! server prints the same zones (`server/draw`): everything is in points, the A4 page 842 by
//! 595. What a zone doesn't say has the same default on both sides.

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

/// The page, in points.
pub const WIDE: f64 = 842.0;
pub const HIGH: f64 = 595.0;

/// The standard certificate's zones (R42), as the server prints them.
pub const STANDARD: &str = include_str!("../../../server/draw/standard.json");

/// Words of one look; what it doesn't say is the zone's.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spacing: Option<f64>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub italic: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub underline: bool,
}

impl Run {
    fn same_look(&self, other: &Run) -> bool {
        Run {
            text: String::new(),
            ..self.clone()
        } == Run {
            text: String::new(),
            ..other.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Zone {
    pub id: String,
    /// name, text, qr, code, image; the standard one also has its mark and its rule.
    pub kind: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub font: String,
    pub weight: u16,
    pub italic: bool,
    pub size: f64,
    pub colour: String,
    pub align: String,
    /// A long name: "two" lines, "shrink", or "both".
    pub long: String,
    /// The space between lines, in percent of the size.
    pub leading: f64,
    pub smallest: f64,
    /// Between letters, in percent of the size.
    pub spacing: f64,
    /// The space kept inside; said only when it isn't the usual one.
    #[serde(skip_serializing_if = "usual_inset")]
    pub inset: f64,
    /// Moves down when the name takes a second line (the standard one's).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub follows: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub runs: Vec<Run>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
}

const INSET: f64 = 4.0;

fn usual_inset(n: &f64) -> bool {
    *n == INSET
}

impl Default for Zone {
    fn default() -> Self {
        Zone {
            id: String::new(),
            kind: "text".into(),
            x: 0.0,
            y: 0.0,
            w: 100.0,
            h: 40.0,
            font: "plex_sans".into(),
            weight: 400,
            italic: false,
            size: 18.0,
            colour: "#0B1422".into(),
            align: "start".into(),
            long: "both".into(),
            leading: 130.0,
            smallest: 12.0,
            spacing: 0.0,
            inset: INSET,
            follows: false,
            runs: Vec::new(),
            file: String::new(),
        }
    }
}

impl Zone {
    /// The whole text, its looks aside.
    pub fn text(&self) -> String {
        self.runs.iter().map(|r| r.text.as_str()).collect()
    }

    /// New words typed: those that stayed keep their look, those added take the look of what
    /// is before them.
    pub fn retype(&mut self, new: &str) {
        let old: Vec<(char, usize)> = letters(&self.runs);
        let new: Vec<char> = new.chars().collect();
        let start = old
            .iter()
            .zip(&new)
            .take_while(|((a, _), b)| a == *b)
            .count();
        let end = old[start..]
            .iter()
            .rev()
            .zip(new[start..].iter().rev())
            .take_while(|((a, _), b)| a == *b)
            .count();
        let look = start
            .checked_sub(1)
            .or((!old.is_empty()).then_some(0))
            .map_or(0, |i| old[i].1);
        let mut now: Vec<(char, usize)> = old[..start].to_vec();
        now.extend(new[start..new.len() - end].iter().map(|c| (*c, look)));
        now.extend_from_slice(&old[old.len() - end..]);
        self.runs = gather(&self.runs, &now);
    }

    /// Changes the look of the letters from `from` to `to` (counted in characters); with
    /// none picked, of the whole text.
    pub fn restyle(&mut self, from: usize, to: usize, change: impl Fn(&mut Run)) {
        let all = self.text().chars().count();
        let (from, to) = if from >= to { (0, all) } else { (from, to) };
        let mut out: Vec<Run> = Vec::new();
        let mut at = 0;
        for r in &self.runs {
            let letters: Vec<char> = r.text.chars().collect();
            let cut = |a: usize, b: usize| -> String {
                let (a, b) = (
                    a.clamp(at, at + letters.len()) - at,
                    b.clamp(at, at + letters.len()) - at,
                );
                letters[a..b.max(a)].iter().collect()
            };
            let mut push = |text: String, picked: bool| {
                if text.is_empty() {
                    return;
                }
                let mut run = Run { text, ..r.clone() };
                if picked {
                    change(&mut run);
                }
                out.push(run);
            };
            push(cut(0, from), false);
            push(cut(from, to), true);
            push(cut(to, usize::MAX), false);
            at += letters.len();
        }
        self.runs = join(out);
    }

    /// The look of the first letter picked, for the toolbar.
    pub fn look_at(&self, from: usize) -> Run {
        let mut at = 0;
        for r in &self.runs {
            at += r.text.chars().count();
            if from < at {
                return r.clone();
            }
        }
        self.runs.last().cloned().unwrap_or_default()
    }

    /// Inside the page, and never smaller than a finger can hold.
    pub fn keep_in(&mut self) {
        self.w = self.w.clamp(8.0, WIDE).round();
        self.h = self.h.clamp(8.0, HIGH).round();
        self.x = self.x.clamp(0.0, WIDE - self.w).round();
        self.y = self.y.clamp(0.0, HIGH - self.h).round();
    }
}

fn letters(runs: &[Run]) -> Vec<(char, usize)> {
    runs.iter()
        .enumerate()
        .flat_map(|(i, r)| r.text.chars().map(move |c| (c, i)))
        .collect()
}

fn gather(looks: &[Run], letters: &[(char, usize)]) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    let mut last = None;
    for (c, look) in letters {
        if last != Some(*look) {
            out.push(Run {
                text: String::new(),
                ..looks.get(*look).cloned().unwrap_or_default()
            });
            last = Some(*look);
        }
        if let Some(r) = out.last_mut() {
            r.text.push(*c);
        }
    }
    join(out)
}

fn join(runs: Vec<Run>) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    for r in runs {
        match out.last_mut() {
            Some(l) if l.same_look(&r) => l.text.push_str(&r.text),
            _ => out.push(r),
        }
    }
    out
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Layout {
    pub zones: Vec<Zone>,
}

impl Layout {
    pub fn standard() -> Self {
        serde_json::from_str(STANDARD).unwrap_or_default()
    }

    /// What "Place the name and QR" puts on a new page: Figma's own places (113:9895), in
    /// ink, or in white when the page is dark there.
    pub fn first(dark: bool) -> Self {
        let colour = if dark { "#F4F4EF" } else { "#0B1422" };
        let zone = |id: &str, kind: &str, x, y, w, h| Zone {
            id: id.into(),
            kind: kind.into(),
            x,
            y,
            w,
            h,
            colour: colour.into(),
            ..Zone::default()
        };
        Layout {
            zones: vec![
                Zone {
                    size: 44.0,
                    weight: 600,
                    leading: 110.0,
                    smallest: 32.0,
                    ..zone("name", "name", 60.0, 190.0, 440.0, 110.0)
                },
                Zone {
                    size: 24.0,
                    weight: 500,
                    runs: vec![Run {
                        text: "took part in {workshop}, {month}".into(),
                        ..Run::default()
                    }],
                    ..zone("line", "text", 60.0, 318.0, 440.0, 64.0)
                },
                zone("qr", "qr", 60.0, 456.0, 90.0, 90.0),
                Zone {
                    size: 12.0,
                    font: "plex_mono".into(),
                    ..zone("code", "code", 160.0, 520.0, 120.0, 24.0)
                },
            ],
        }
    }

    pub fn zone(&self, id: &str) -> Option<&Zone> {
        self.zones.iter().find(|z| z.id == id)
    }

    /// A name no zone has yet.
    pub fn new_id(&self, kind: &str) -> String {
        (1..)
            .map(|n| format!("{kind}-{n}"))
            .find(|id| self.zone(id).is_none())
            .unwrap_or_default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Design {
    pub id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub fitted: bool,
    pub layout: Layout,
    /// The uploaded file's name, size and type.
    pub file: String,
    pub size: u64,
    pub mime: String,
    pub by: Option<String>,
    pub on: String,
    /// The workshops that have it.
    pub used_by: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Font {
    pub id: String,
    pub family: String,
    pub weight: u16,
    pub italic: bool,
    pub by: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ForWorkshop {
    pub id: String,
    pub name: String,
    /// "2026-12": the last session's.
    pub month: Option<String>,
    /// Its own design, where a certificate can be made for it (P4.10).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub design: Option<String>,
}

/// What the editor opens.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Editor {
    pub may_edit: bool,
    pub workshop: Option<ForWorkshop>,
    /// None: the standard one.
    pub design: Option<Design>,
    pub longest: Option<String>,
    /// Who signs the standard one.
    pub president: Option<String>,
    pub fonts: Vec<Font>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Designs {
    pub may_edit: bool,
    pub standard_uses: u32,
    pub designs: Vec<Design>,
    /// What their words are written in.
    pub fonts: Vec<Font>,
}

/// What an upload became.
#[derive(Debug, Clone, PartialEq)]
pub enum Sent {
    Design(String),
    Font(String),
    Image(String),
    /// Its size in pixels: fitted inside A4, or another one.
    NotA4(u32, u32),
}

fn sent(v: &Value) -> Option<Sent> {
    let id = |k: &str| v[k].as_str().map(str::to_string);
    if let Some(size) = v["not_a4"].as_array() {
        let side = |i: usize| size.get(i)?.as_u64().and_then(|n| u32::try_from(n).ok());
        return Some(Sent::NotA4(side(0)?, side(1)?));
    }
    id("design")
        .map(Sent::Design)
        .or_else(|| id("font").map(Sent::Font))
        .or_else(|| id("image").map(Sent::Image))
}

impl Supa {
    pub async fn certificate_editor(
        &self,
        session: &Session,
        workshop: Option<&str>,
        design: Option<&str>,
    ) -> Result<Editor, ErrorCode> {
        let v = self
            .rpc(
                session,
                "certificate_editor",
                json!({ "workshop": workshop, "design": design }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn certificate_designs(&self, session: &Session) -> Result<Designs, ErrorCode> {
        let v = self.rpc(session, "certificate_designs", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn save_certificate_design(
        &self,
        session: &Session,
        design: &str,
        name: &str,
        layout: &Layout,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_certificate_design",
            json!({ "design": design, "name": name, "layout": layout }),
        )
        .await
        .map(|_| ())
    }

    /// The design a workshop's certificates have; none is the standard one.
    pub async fn choose_certificate_design(
        &self,
        session: &Session,
        workshop: &str,
        design: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "choose_certificate_design",
            json!({ "workshop": workshop, "design": design }),
        )
        .await
        .map(|_| ())
    }

    /// A one-time link to send a page ("design"), a "font" or an "image" to. `workshop`: the
    /// page becomes that workshop's; `design`: it takes that one's place.
    pub async fn certificate_link(
        &self,
        session: &Session,
        what: &str,
        name: &str,
        size: u64,
        workshop: Option<&str>,
        design: Option<&str>,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "certificate",
                json!({ "do": "start", "what": what, "name": name, "size": size,
                        "workshop": workshop, "design": design }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    pub async fn certificate_sent(
        &self,
        session: &Session,
        drive_id: &str,
        called: &str,
        fitted: bool,
    ) -> Result<Sent, ErrorCode> {
        let v = self
            .call(
                session,
                "certificate",
                json!({ "do": "finish", "drive_id": drive_id, "called": called, "fitted": fitted }),
            )
            .await?;
        sent(&v).ok_or(ErrorCode::D500)
    }

    /// An upload given up: it doesn't stay on the Drive.
    pub async fn certificate_leave(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "certificate",
            json!({ "do": "leave", "drive_id": drive_id }),
        )
        .await
        .map(|_| ())
    }

    /// The picture of a design's page ("design"), an image zone's ("image"), a font's file
    /// ("font").
    pub async fn certificate_part(
        &self,
        session: &Session,
        part: &str,
        id: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.media_bytes(
            session,
            format!(
                "{}/api/certificate?{part}={id}",
                crate::drive::server_url().trim_end_matches('/')
            ),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line() -> Zone {
        Layout::first(true).zone("line").cloned().unwrap()
    }

    #[test]
    fn some_words_take_a_look_of_their_own() {
        let mut z = line();
        z.restyle(13, 23, |r| r.bold = true);
        let texts: Vec<_> = z.runs.iter().map(|r| (r.text.as_str(), r.bold)).collect();
        assert_eq!(
            texts,
            [
                ("took part in ", false),
                ("{workshop}", true),
                (", {month}", false)
            ]
        );
        assert!(z.look_at(14).bold && !z.look_at(2).bold);
        z.restyle(0, 0, |r| r.bold = false);
        assert_eq!(z.runs.len(), 1, "one look again, one run again");
    }

    #[test]
    fn typing_keeps_the_looks_around() {
        let mut z = line();
        z.restyle(13, 23, |r| r.bold = true);
        z.retype("took part in the {workshop}, {month}");
        assert_eq!(z.text(), "took part in the {workshop}, {month}");
        assert_eq!(z.runs[1].text, "{workshop}");
        z.retype("");
        assert!(z.runs.is_empty());
        z.retype("Bravo é");
        assert_eq!(z.text(), "Bravo é");
        z.retype("Bravo, é");
        assert_eq!(z.text(), "Bravo, é");
    }

    #[test]
    fn a_zone_stays_on_the_page() {
        let mut z = line();
        (z.x, z.y, z.w) = (-20.0, 590.0, 2.0);
        z.keep_in();
        assert_eq!((z.x, z.y, z.w), (0.0, HIGH - 64.0, 8.0));
    }

    #[test]
    fn the_standard_one_is_read_and_a_new_one_has_what_a_check_needs() {
        assert_eq!(Layout::standard().zones.len(), 8);
        let first = Layout::first(false);
        for kind in ["name", "qr", "code"] {
            assert!(first.zones.iter().any(|z| z.kind == kind));
        }
        assert_eq!(first.new_id("text"), "text-1");
        let kept = serde_json::to_value(&first).unwrap();
        assert!(kept["zones"][0].get("runs").is_none());
        assert_eq!(serde_json::from_value::<Layout>(kept).unwrap(), first);
    }

    /// One certificate can have the standard page's zones as its own: they go and come back whole.
    #[test]
    fn the_standard_zones_are_kept_whole() {
        let standard = Layout::standard();
        let kept = serde_json::to_value(&standard).unwrap();
        assert_eq!(kept["zones"][1]["inset"], 0.0);
        assert_eq!(kept["zones"][2]["follows"], true);
        assert!(kept["zones"][0].get("inset").is_none());
        assert_eq!(serde_json::from_value::<Layout>(kept).unwrap(), standard);
    }

    #[test]
    fn reads_what_an_upload_became() {
        assert_eq!(
            sent(&json!({ "not_a4": [1920, 1080] })),
            Some(Sent::NotA4(1920, 1080))
        );
        assert_eq!(
            sent(&json!({ "design": "d" })),
            Some(Sent::Design("d".into()))
        );
        assert_eq!(sent(&json!({})), None);
    }
}
