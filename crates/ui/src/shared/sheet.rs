//! A spreadsheet or a .zip read on the device, without a server: CSV as Excel and Google
//! Sheets write it, .xlsx, and what is inside a .zip. The unpacking and the XML are the
//! browser's own.

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

// web-sys keeps the browser's own unpacking behind a build flag.
#[wasm_bindgen(inline_js = r#"
export async function inflate(blob) {
  const s = blob.stream().pipeThrough(new DecompressionStream('deflate-raw'));
  return await new Response(s).blob();
}
"#)]
extern "C" {
    #[wasm_bindgen(catch)]
    async fn inflate(blob: &web_sys::Blob) -> Result<JsValue, JsValue>;
}

/// Its rows that say something, each with its number as the sheet shows it.
pub type Table = Vec<(u32, Vec<String>)>;

/// The most one piece of a .zip may be once unpacked: a real photo or sheet is under it.
const UNPACKED: u32 = 100_000_000;

// ---- CSV

/// The rows of a CSV. Excel separates with semicolons where the comma is the decimal mark, as
/// in French; a sheet pasted from elsewhere has tabs.
pub fn csv(text: &str) -> Table {
    let text = text.trim_start_matches('\u{feff}');
    let (mark, mut line, text) = match text.split_once('\n') {
        // Excel's own first line, that says the separator.
        Some((first, rest)) if first.trim_end().len() == 5 && first.starts_with("sep=") => {
            (first.chars().nth(4).unwrap_or(','), 2, rest)
        }
        _ => (separator(text), 1, text),
    };
    let mut table = Table::new();
    let mut row = Vec::new();
    let mut cell = String::new();
    let (mut quoted, mut starts) = (false, line);
    let mut chars = text.chars().peekable();
    let mut end = |row: &mut Vec<String>, starts: u32| {
        if row.iter().any(|c| !c.is_empty()) {
            table.push((starts, std::mem::take(row)));
        }
        row.clear();
    };
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                cell.push('"');
            }
            '"' if quoted => quoted = false,
            '"' if cell.trim().is_empty() => {
                cell.clear();
                quoted = true;
            }
            '\n' => {
                line += 1;
                if quoted {
                    cell.push('\n');
                    continue;
                }
                row.push(std::mem::take(&mut cell).trim().to_string());
                end(&mut row, starts);
                starts = line;
            }
            '\r' => {}
            c if c == mark && !quoted => row.push(std::mem::take(&mut cell).trim().to_string()),
            c => cell.push(c),
        }
    }
    row.push(cell.trim().to_string());
    end(&mut row, starts);
    // The app's own export keeps a formula from starting with a quote; it isn't part of the text.
    for (_, row) in &mut table {
        for c in row {
            if let Some(r) = c.strip_prefix('\'')
                && r.starts_with(['=', '+', '-', '@'])
            {
                *c = r.to_string();
            }
        }
    }
    table
}

/// What the first line is cut with.
fn separator(text: &str) -> char {
    let mut quoted = false;
    let mut n = [(',', 0), (';', 0), ('\t', 0)];
    for c in text.chars() {
        match c {
            '"' => quoted = !quoted,
            '\n' if !quoted => break,
            c if !quoted => n.iter_mut().filter(|x| x.0 == c).for_each(|x| x.1 += 1),
            _ => {}
        }
    }
    // The first of the most frequent.
    let most = n.iter().map(|x| x.1).max().unwrap_or(0);
    n.iter().find(|x| x.1 == most).map_or(',', |x| x.0)
}

/// The text of a file: UTF-8, what Excel calls Unicode, or Windows' own letters, the Arabic
/// ones when `arabic`. None when it isn't text.
pub fn text(bytes: &[u8], arabic: bool) -> Option<String> {
    let label = match bytes {
        [0xff, 0xfe, ..] => "utf-16le",
        [0xfe, 0xff, ..] => "utf-16be",
        _ => match std::str::from_utf8(bytes) {
            Ok(s) => return (!s.contains('\0')).then(|| s.to_string()),
            Err(_) if bytes.contains(&0) => return None,
            Err(_) if arabic => "windows-1256",
            Err(_) => "windows-1252",
        },
    };
    web_sys::TextDecoder::new_with_label(label)
        .ok()?
        .decode_with_u8_array(bytes)
        .ok()
}

// ---- Zip

/// One file inside a .zip, not unpacked yet.
#[derive(Debug, Clone)]
pub struct Packed {
    /// Its name, without the folders it is in.
    pub name: String,
    /// With them.
    pub path: String,
    entry: Entry,
    zip: web_sys::Blob,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    path: String,
    /// 0 as it is, 8 deflated.
    method: u16,
    packed: u32,
    size: u32,
    /// Where its own heading starts.
    at: u32,
}

fn u16_at(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}
fn u32_at(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// Where the list of what is inside starts, and how long it is: said at the end of a .zip.
fn list_place(tail: &[u8]) -> Option<(u32, u32)> {
    let at = (0..tail.len().checked_sub(21)?)
        .rev()
        .find(|&i| tail[i..].starts_with(b"PK\x05\x06"))?;
    Some((u32_at(tail, at + 16)?, u32_at(tail, at + 12)?))
}

fn entries(list: &[u8]) -> Option<Vec<Entry>> {
    let mut all = Vec::new();
    let mut at = 0;
    while list.get(at..).is_some_and(|l| l.starts_with(b"PK\x01\x02")) {
        let name = u16_at(list, at + 28)? as usize;
        let more = u16_at(list, at + 30)? as usize + u16_at(list, at + 32)? as usize;
        let path = String::from_utf8_lossy(list.get(at + 46..at + 46 + name)?).replace('\\', "/");
        all.push(Entry {
            path,
            method: u16_at(list, at + 10)?,
            packed: u32_at(list, at + 20)?,
            size: u32_at(list, at + 24)?,
            at: u32_at(list, at + 42)?,
        });
        at += 46 + name + more;
    }
    (at == list.len()).then_some(all)
}

/// The bytes of a piece of a file.
pub async fn bytes(of: &web_sys::Blob) -> Option<Vec<u8>> {
    let buffer = JsFuture::from(of.array_buffer()).await.ok()?;
    Some(js_sys::Uint8Array::new(&buffer).to_vec())
}

fn slice(of: &web_sys::Blob, from: f64, to: f64) -> Option<web_sys::Blob> {
    of.slice_with_f64_and_f64(from, to).ok()
}

/// What is inside a .zip, without folders and hidden files. None when it isn't one.
pub async fn unzip(zip: &web_sys::Blob) -> Option<Vec<Packed>> {
    let size = zip.size();
    // The end may have a comment after it, of 65535 bytes at most.
    let tail = bytes(&slice(zip, (size - 65_557.0).max(0.0), size)?).await?;
    let (from, long) = list_place(&tail)?;
    let (from, to) = (f64::from(from), f64::from(from) + f64::from(long));
    if to > size {
        return None;
    }
    let list = entries(&bytes(&slice(zip, from, to)?).await?)?;
    let shows = |e: &Entry| {
        !e.path.ends_with('/')
            && !e
                .path
                .split('/')
                .any(|p| p.starts_with('.') || p == "__MACOSX")
    };
    Some(
        list.into_iter()
            .filter(shows)
            .map(|e| Packed {
                name: e.path.rsplit('/').next().unwrap_or_default().to_string(),
                path: e.path.clone(),
                entry: e,
                zip: zip.clone(),
            })
            .collect(),
    )
}

impl Packed {
    /// The file itself. None when it can't be unpacked.
    pub async fn open(&self) -> Option<web_sys::Blob> {
        let e = &self.entry;
        if e.size > UNPACKED {
            return None;
        }
        // Its own heading has its name again, and may have more after it than the list says.
        let at = f64::from(e.at);
        let head = bytes(&slice(&self.zip, at, at + 30.0)?).await?;
        if !head.starts_with(b"PK\x03\x04") {
            return None;
        }
        let from = at + 30.0 + f64::from(u16_at(&head, 26)?) + f64::from(u16_at(&head, 28)?);
        let packed = slice(&self.zip, from, from + f64::from(e.packed))?;
        match e.method {
            0 => Some(packed),
            8 => inflated(&packed).await.ok(),
            _ => None,
        }
    }

    async fn text(&self) -> Option<String> {
        String::from_utf8(bytes(&self.open().await?).await?).ok()
    }
}

async fn inflated(packed: &web_sys::Blob) -> Result<web_sys::Blob, JsValue> {
    inflate(packed).await?.dyn_into()
}

// ---- Excel

/// Whether what is inside is an Excel workbook.
pub fn is_workbook(inside: &[Packed]) -> bool {
    inside.iter().any(|p| p.path == "xl/workbook.xml")
}

fn tags(of: &web_sys::Element, name: &str) -> Vec<web_sys::Element> {
    // Some programs write every tag with a prefix.
    let Ok(l) = of.get_elements_by_tag_name_ns(Some("*"), name) else {
        return vec![];
    };
    (0..l.length()).filter_map(|i| l.item(i)).collect()
}

fn parsed(xml: &str) -> Option<web_sys::Element> {
    web_sys::DomParser::new()
        .ok()?
        .parse_from_string(xml, web_sys::SupportedType::ApplicationXml)
        .ok()?
        .document_element()
}

/// The words of a cell, without the small readings over Japanese ones.
fn words(of: &web_sys::Element) -> String {
    tags(of, "t")
        .iter()
        .filter(|t| t.closest("rPh").ok().flatten().is_none())
        .filter_map(|t| t.text_content())
        .collect()
}

/// 0 for "A12", 27 for "AB3".
fn column(reference: &str) -> Option<usize> {
    let n = reference
        .bytes()
        .take_while(u8::is_ascii_uppercase)
        .try_fold(0usize, |n, b| {
            n.checked_mul(26)?.checked_add(usize::from(b - b'A') + 1)
        })?;
    // Excel stops at XFD.
    n.checked_sub(1).filter(|n| *n < 16_384)
}

/// The rows of a workbook's first sheet.
pub async fn workbook(inside: &[Packed]) -> Option<Table> {
    let find = |path: &str| inside.iter().find(|p| p.path == path);
    let book = parsed(&find("xl/workbook.xml")?.text().await?)?;
    let first = tags(&book, "sheet").into_iter().next()?;
    let id = first
        .get_attribute("r:id")
        .or_else(|| {
            let l = first.attributes();
            (0..l.length())
                .filter_map(|i| l.item(i))
                .find(|a| a.local_name() == "id")
                .map(|a| a.value())
        })
        .unwrap_or_default();
    let links = parsed(&find("xl/_rels/workbook.xml.rels")?.text().await?)?;
    let target = tags(&links, "Relationship")
        .iter()
        .find(|r| r.get_attribute("Id").as_deref() == Some(&id))?
        .get_attribute("Target")?;
    let path = match target.strip_prefix('/') {
        Some(whole) => whole.to_string(),
        None => format!("xl/{target}"),
    };
    let shared: Vec<String> = match find("xl/sharedStrings.xml") {
        Some(p) => tags(&parsed(&p.text().await?)?, "si")
            .iter()
            .map(words)
            .collect(),
        None => vec![],
    };
    let sheet = parsed(&find(&path)?.text().await?)?;
    let mut table = Table::new();
    let mut last = 0;
    for row in tags(&sheet, "row") {
        last = row
            .get_attribute("r")
            .and_then(|r| r.parse().ok())
            .unwrap_or(last + 1);
        let mut cells: Vec<String> = Vec::new();
        for c in tags(&row, "c") {
            let at = c
                .get_attribute("r")
                .and_then(|r| column(&r))
                .unwrap_or(cells.len());
            let value = || {
                tags(&c, "v")
                    .first()
                    .and_then(|v| v.text_content())
                    .unwrap_or_default()
            };
            let said = match c.get_attribute("t").as_deref() {
                Some("s") => value()
                    .parse::<usize>()
                    .ok()
                    .and_then(|i| shared.get(i).cloned())
                    .unwrap_or_default(),
                Some("inlineStr") => words(&c),
                // "#N/A" and the like say nothing.
                Some("e") => String::new(),
                _ => value(),
            };
            if !said.trim().is_empty() {
                if cells.len() <= at {
                    cells.resize(at + 1, String::new());
                }
                cells[at] = said.trim().to_string();
            }
        }
        if !cells.is_empty() {
            table.push((last, cells));
        }
    }
    Some(table)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows(text: &str) -> Vec<(u32, Vec<String>)> {
        csv(text)
    }
    fn row(at: u32, cells: &[&str]) -> (u32, Vec<String>) {
        (at, cells.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn reads_a_csv_as_excel_and_google_write_it() {
        assert_eq!(
            rows("\u{feff}Code,Name\r\nSEN-001,\"Wires, 40 pins\"\r\n"),
            [
                row(1, &["Code", "Name"]),
                row(2, &["SEN-001", "Wires, 40 pins"])
            ]
        );
        // French Excel.
        assert_eq!(
            rows("Code;Nom;Combien\nRC-01;Résistance 4,7 k;100"),
            [
                row(1, &["Code", "Nom", "Combien"]),
                row(2, &["RC-01", "Résistance 4,7 k", "100"])
            ]
        );
        assert_eq!(rows("sep=;\na;b\n")[0], row(2, &["a", "b"]));
        assert_eq!(rows("a\tb")[0], row(1, &["a", "b"]));
        // Quotes and lines inside a cell; empty lines count but say nothing.
        assert_eq!(
            rows("Name,About\n\n\"5\"\" screen\",\"two\nlines\"\nx,y"),
            [
                row(1, &["Name", "About"]),
                row(3, &["5\" screen", "two\nlines"]),
                row(5, &["x", "y"])
            ]
        );
        assert_eq!(
            rows("\"'-12 V\",a")[0].1[0],
            "-12 V",
            "as the app exports it"
        );
        assert!(rows(",,\n\n").is_empty());
    }

    #[test]
    fn text_is_text() {
        assert_eq!(text("é".as_bytes(), false).as_deref(), Some("é"));
        assert_eq!(text(b"%PDF\x00\xff", false), None);
    }

    #[test]
    fn finds_what_a_zip_holds() {
        // Two entries' lines of the list, then its end.
        let mut list = Vec::new();
        for (name, method, packed, size, at) in [
            ("photos.csv", 8u16, 30u32, 90u32, 0u32),
            ("photos/SEN-001.png", 0, 500, 500, 70),
        ] {
            let mut e = b"PK\x01\x02".to_vec();
            e.extend([0; 6]);
            e.extend(method.to_le_bytes());
            e.extend([0; 8]);
            e.extend(packed.to_le_bytes());
            e.extend(size.to_le_bytes());
            e.extend((name.len() as u16).to_le_bytes());
            e.extend(2u16.to_le_bytes());
            e.extend([0; 10]);
            e.extend(at.to_le_bytes());
            e.extend(name.as_bytes());
            e.extend([9, 9]);
            list.extend(e);
        }
        let mut tail = b"PK\x05\x06".to_vec();
        tail.extend([0; 8]);
        tail.extend((list.len() as u32).to_le_bytes());
        tail.extend(600u32.to_le_bytes());
        tail.extend([3, 0, b'x', b'y', b'z']);
        assert_eq!(list_place(&tail), Some((600, list.len() as u32)));
        let all = entries(&list).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(
            (all[1].path.as_str(), all[1].method, all[1].at),
            ("photos/SEN-001.png", 0, 70)
        );
        assert_eq!(all[0].size, 90);
        assert_eq!(list_place(b"not a zip"), None);
        assert_eq!(entries(&list[..60]), None, "cut short");
    }

    #[test]
    fn a_column_has_letters() {
        assert_eq!(column("A1"), Some(0));
        assert_eq!(column("AB12"), Some(27));
        assert_eq!(column("12"), None);
        assert_eq!(column("ZZZZZZZZZZZZZZZZZ1"), None);
    }
}
