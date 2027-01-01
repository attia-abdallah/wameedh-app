//! Formatted text (R69, R136, R34): what the app's one text editor writes and its reader
//! shows. It is a list of blocks, never HTML; the database keeps only the kinds below and
//! safe links (`app.valid_blocks`). A kind a newer app added reads as `Unknown`: the reader
//! leaves it out, and the editor doesn't open a text that has one, so nothing is lost.

use serde::{Deserialize, Serialize};

pub use crate::notify::Piece;

/// What a stretch of text may hold in the database, its pieces together.
pub const LONGEST: usize = 4000;
/// What a piece of code may.
pub const LONGEST_CODE: usize = 20_000;
/// A table's most rows and columns.
pub const ROWS: usize = 50;
pub const COLUMNS: usize = 10;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "k", rename_all = "lowercase")]
pub enum Block {
    /// A paragraph.
    P { c: Vec<Piece> },
    /// A bulleted list.
    Ul { items: Vec<Vec<Piece>> },
    /// A numbered one.
    Ol { items: Vec<Vec<Piece>> },
    /// Code, left to right in every language.
    Code { t: String },
    /// Rows of cells; the first row is the heads.
    Table { rows: Vec<Vec<Vec<Piece>>> },
    /// A picture or GIF by its file's id; `name` is its caption.
    Picture {
        file: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        gif: bool,
    },
    /// A video by its file's id; `name` is its file's.
    Video {
        file: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// A video on YouTube or Drive, by its id there.
    Clip {
        at: Site,
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    #[serde(other)]
    Unknown,
}

/// Where a video is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Site {
    Youtube,
    Drive,
}

impl Site {
    pub fn key(self) -> &'static str {
        match self {
            Site::Youtube => "youtube",
            Site::Drive => "drive",
        }
    }

    pub fn of(key: &str) -> Option<Self> {
        [Site::Youtube, Site::Drive]
            .into_iter()
            .find(|s| s.key() == key)
    }

    /// As it is called in every language.
    pub fn name(self) -> &'static str {
        match self {
            Site::Youtube => "YouTube",
            Site::Drive => "Google Drive",
        }
    }

    /// The picture that stands for the video until it plays.
    pub fn poster(self, id: &str) -> String {
        match self {
            Site::Youtube => format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"),
            Site::Drive => format!("https://drive.google.com/thumbnail?id={id}&sz=w800"),
        }
    }

    /// Its player, which starts by itself: it was pressed.
    pub fn player(self, id: &str) -> String {
        match self {
            Site::Youtube => {
                format!(
                    "https://www.youtube-nocookie.com/embed/{id}?autoplay=1&rel=0&playsinline=1"
                )
            }
            Site::Drive => format!("https://drive.google.com/file/d/{id}/preview"),
        }
    }
}

/// The video a link leads to: a YouTube or Google Drive address, however it was copied.
pub fn clip_of(link: &str) -> Option<(Site, String)> {
    let link = link.trim();
    let rest = link
        .strip_prefix("https://")
        .or_else(|| link.strip_prefix("http://"))
        .unwrap_or(link);
    let (host, rest) = rest.split_once('/')?;
    let host = host.to_ascii_lowercase();
    let host = ["www.", "m.", "music."]
        .iter()
        .find_map(|p| host.strip_prefix(p))
        .unwrap_or(&host);
    let rest = rest.split('#').next().unwrap_or_default();
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
    let asked = |name: &str| {
        query
            .split('&')
            .filter_map(|q| q.split_once('='))
            .find_map(|(k, v)| (k == name).then(|| v.to_string()))
    };
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    let (site, id) = match (host, parts.as_slice()) {
        ("youtu.be", [id, ..]) => (Site::Youtube, id.to_string()),
        ("youtube.com", ["watch"]) => (Site::Youtube, asked("v")?),
        ("youtube.com" | "youtube-nocookie.com", ["shorts" | "embed" | "live" | "v", id, ..]) => {
            (Site::Youtube, id.to_string())
        }
        ("drive.google.com", ["file", "d", id, ..]) => (Site::Drive, id.to_string()),
        ("drive.google.com", ["file", "u", _, "d", id, ..]) => (Site::Drive, id.to_string()),
        ("drive.google.com", ["open" | "uc"]) => (Site::Drive, asked("id")?),
        _ => return None,
    };
    let long = match site {
        Site::Youtube => id.len() == 11,
        Site::Drive => (20..=100).contains(&id.len()),
    };
    let plain = id
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    (long && plain).then_some((site, id))
}

impl Block {
    /// The file it shows.
    pub fn file(&self) -> Option<&str> {
        match self {
            Block::Picture { file, .. } | Block::Video { file, .. } => Some(file),
            _ => None,
        }
    }
}

/// A link a text may carry: https, http or mailto, as the database takes it.
pub fn is_safe_link(href: &str) -> bool {
    let rest = ["https://", "http://", "mailto:"]
        .iter()
        .find_map(|s| href.strip_prefix(s));
    rest.is_some_and(|r| {
        !r.is_empty() && !r.contains(|c: char| c.is_whitespace() || "\"<>".contains(c))
    })
}

/// Neighbours with the same marks as one piece; no empty pieces, no blank at the end, and no
/// link that isn't safe.
pub fn tidy(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for mut p in pieces.into_iter().filter(|p| !p.t.is_empty()) {
        p.href = p.href.filter(|h| is_safe_link(h));
        match out.last_mut() {
            Some(last) if (last.b, last.i, last.u, &last.href) == (p.b, p.i, p.u, &p.href) => {
                last.t.push_str(&p.t)
            }
            _ => out.push(p),
        }
    }
    while let Some(last) = out.last_mut() {
        let kept = last.t.trim_end_matches(['\n', ' ']).len();
        if kept > 0 {
            last.t.truncate(kept);
            break;
        }
        out.pop();
    }
    out
}

/// Pieces cut where one stretch would be longer than the database keeps.
fn fit(pieces: Vec<Piece>) -> Vec<Vec<Piece>> {
    let mut out = vec![Vec::new()];
    let mut room = LONGEST;
    for p in pieces {
        let mut left: Vec<char> = p.t.chars().collect();
        while !left.is_empty() {
            if room == 0 || out.last().is_some_and(|l| l.len() == 300) {
                out.push(Vec::new());
                room = LONGEST;
            }
            let rest = left.split_off(left.len().min(room));
            room -= left.len();
            if let Some(l) = out.last_mut() {
                l.push(Piece {
                    t: left.into_iter().collect(),
                    ..p.clone()
                });
            }
            left = rest;
        }
    }
    out
}

/// A text ready to keep: no empty paragraph or list at its ends, none longer than the database
/// takes. An empty line between two paragraphs stays.
pub fn ready(blocks: Vec<Block>) -> Vec<Block> {
    let items = |items: Vec<Vec<Piece>>| -> Vec<Vec<Piece>> {
        items
            .into_iter()
            .flat_map(|i| fit(tidy(i)))
            .filter(|i| !i.is_empty())
            .take(200)
            .collect()
    };
    let mut out: Vec<Block> = Vec::new();
    for b in blocks {
        match b {
            Block::P { c } => {
                for c in fit(tidy(c)) {
                    if !(c.is_empty() && out.is_empty()) {
                        out.push(Block::P { c });
                    }
                }
            }
            Block::Ul { items: i } => {
                let i = items(i);
                if !i.is_empty() {
                    out.push(Block::Ul { items: i });
                }
            }
            Block::Ol { items: i } => {
                let i = items(i);
                if !i.is_empty() {
                    out.push(Block::Ol { items: i });
                }
            }
            Block::Code { t } => {
                let t: String = t.trim_end().chars().take(LONGEST_CODE).collect();
                if !t.is_empty() {
                    out.push(Block::Code { t });
                }
            }
            Block::Table { mut rows } => {
                let wide = rows.iter().map(Vec::len).max().unwrap_or(0).min(COLUMNS);
                rows.truncate(ROWS);
                for r in &mut rows {
                    r.resize(wide, Vec::new());
                    for c in r.iter_mut() {
                        *c = fit(tidy(std::mem::take(c))).swap_remove(0);
                    }
                }
                if rows.iter().flatten().any(|c| !c.is_empty()) {
                    out.push(Block::Table { rows });
                }
            }
            b => out.push(b),
        }
    }
    while matches!(out.last(), Some(Block::P { c }) if c.is_empty()) {
        out.pop();
    }
    out
}

/// Words kept before they could be formatted: a paragraph for each line.
pub fn from_plain(words: &str) -> Vec<Block> {
    if words.trim().is_empty() {
        return Vec::new();
    }
    words
        .lines()
        .map(|l| Block::P {
            c: tidy(vec![Piece {
                t: l.into(),
                ..Piece::default()
            }]),
        })
        .collect()
}

/// The words of a text, a line for each paragraph, item and row, as `app.blocks_text` says.
pub fn plain(blocks: &[Block]) -> String {
    let words = |c: &[Piece]| c.iter().map(|p| p.t.as_str()).collect::<String>();
    let mut lines = Vec::new();
    for b in blocks {
        match b {
            Block::P { c } => lines.push(words(c)),
            Block::Code { t } => lines.push(t.clone()),
            Block::Ul { items } | Block::Ol { items } => {
                lines.extend(items.iter().map(|i| words(i)))
            }
            Block::Table { rows } => lines.extend(rows.iter().map(|r| {
                r.iter()
                    .filter(|c| !c.is_empty())
                    .map(|c| words(c))
                    .collect::<Vec<_>>()
                    .join(", ")
            })),
            Block::Picture { .. } | Block::Video { .. } | Block::Clip { .. } | Block::Unknown => {}
        }
    }
    lines.join("\n").trim_matches([' ', '\n']).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_become_a_text_and_back() {
        let said = "The podium.\n\nThe team";
        let text = from_plain(said);
        assert_eq!(text.len(), 3);
        assert_eq!(plain(&text), said);
        assert_eq!(from_plain(" \n"), vec![]);
        let more = [
            Block::Ol {
                items: vec![vec![p("One "), p("two")], vec![p("Three")]],
            },
            Block::Table {
                rows: vec![vec![vec![p("Who")], vec![], vec![p("When")]]],
            },
        ];
        assert_eq!(plain(&more), "One two\nThree\nWho, When");
    }

    fn p(t: &str) -> Piece {
        Piece {
            t: t.into(),
            ..Piece::default()
        }
    }

    #[test]
    fn a_video_s_link_however_it_was_copied() {
        let yt = Some((Site::Youtube, "dQw4w9WgXcQ".to_string()));
        for l in [
            "youtu.be/dQw4w9WgXcQ",
            " https://youtu.be/dQw4w9WgXcQ?si=abc&t=4 ",
            "https://www.youtube.com/watch?app=desktop&v=dQw4w9WgXcQ&t=1s",
            "https://m.youtube.com/shorts/dQw4w9WgXcQ",
            "https://youtube.com/live/dQw4w9WgXcQ?feature=share",
        ] {
            assert_eq!(clip_of(l), yt, "{l}");
        }
        let id = "1AbCdEfGhIjKlMnOpQrStUvWxYz012345";
        let drive = Some((Site::Drive, id.to_string()));
        for l in [
            format!("https://drive.google.com/file/d/{id}/view?usp=sharing"),
            format!("https://drive.google.com/file/u/1/d/{id}/view"),
            format!("https://drive.google.com/open?id={id}"),
        ] {
            assert_eq!(clip_of(&l), drive, "{l}");
        }
        for l in [
            "instagram.com/p/C9x",
            "https://youtube.com/@wameedh",
            "https://youtu.be/short",
            "https://youtu.be/dQw4w9WgX\"Q",
            "https://evil.com/watch?v=dQw4w9WgXcQ",
            "",
        ] {
            assert_eq!(clip_of(l), None, "{l}");
        }
    }

    #[test]
    fn a_text_travels_as_blocks() {
        let text = vec![
            Block::P { c: vec![p("Hi")] },
            Block::Picture {
                file: "a".into(),
                name: None,
                gif: true,
            },
        ];
        let v = serde_json::to_value(&text).unwrap();
        assert_eq!(
            v,
            serde_json::json!([{"k":"p","c":[{"t":"Hi"}]},{"k":"picture","file":"a","gif":true}])
        );
        assert_eq!(serde_json::from_value::<Vec<Block>>(v).unwrap(), text);
    }

    #[test]
    fn a_kind_nobody_knows_doesnt_stop_the_text() {
        let v = serde_json::json!([{"k":"html","t":"<script>"},{"k":"p","c":[]}]);
        let b: Vec<Block> = serde_json::from_value(v).unwrap();
        assert_eq!(b, vec![Block::Unknown, Block::P { c: vec![] }]);
    }

    #[test]
    fn only_web_addresses_and_emails_are_links() {
        for yes in ["https://a.dz/b", "http://a.dz", "mailto:a@b.dz"] {
            assert!(is_safe_link(yes), "{yes}");
        }
        for no in [
            "javascript:alert(1)",
            "data:text/html,x",
            "https://",
            "https://a b",
            "https://a\"b",
            " https://a.dz",
        ] {
            assert!(!is_safe_link(no), "{no}");
        }
        let bad = Piece {
            href: Some("javascript:x".into()),
            ..p("click")
        };
        assert_eq!(tidy(vec![p("a "), bad]), vec![p("a click")]);
    }

    #[test]
    fn what_is_empty_isnt_kept() {
        let empty = Block::P { c: vec![] };
        let text = ready(vec![
            empty.clone(),
            Block::P { c: vec![p("a")] },
            empty.clone(),
            Block::P {
                c: vec![p("b\n "), p("")],
            },
            Block::Ul {
                items: vec![vec![p(" ")], vec![]],
            },
            Block::Code { t: "\n".into() },
            Block::Table {
                rows: vec![vec![vec![], vec![]]],
            },
            empty.clone(),
        ]);
        assert_eq!(
            text,
            vec![
                Block::P { c: vec![p("a")] },
                empty,
                Block::P { c: vec![p("b")] }
            ]
        );
    }

    #[test]
    fn a_table_is_as_wide_everywhere() {
        let t = ready(vec![Block::Table {
            rows: vec![vec![vec![p("Who")]], vec![vec![], vec![p("x")]]],
        }]);
        let Block::Table { rows } = &t[0] else {
            panic!()
        };
        assert!(rows.iter().all(|r| r.len() == 2));
    }

    #[test]
    fn a_very_long_paragraph_is_cut() {
        let t = ready(vec![Block::P {
            c: vec![p(&"é".repeat(LONGEST + 5))],
        }]);
        assert_eq!(t.len(), 2);
        assert_eq!(
            t[1],
            Block::P {
                c: vec![p("ééééé")]
            }
        );
    }
}
