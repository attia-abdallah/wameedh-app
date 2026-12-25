//! P5.10 Export an album (PC 171:21563, phone 171:22318; R57): its list as CSV or PDF with
//! the columns ticked, and the pictures themselves as a ZIP. Everything is put together on
//! the device; closing the dialog doesn't stop the ZIP.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::auth::Session;
use wameedh_supa::media::ExportRow;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, Sheet, StatusTag, Tone};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::people::save_blob;
use crate::screens::upload_media::size_text;
use crate::zip::{Crc, Zip, clean, unlike};

/// A file is asked for in parts, so a dropped connection costs one part and not the file.
const PART: u64 = 8_000_000;
/// Files on their way at the same time.
const TOGETHER: usize = 4;
/// Past this a ZIP is closed and another begun: a device can't hold a very large one.
const ZIP_MOST: u64 = 1_000_000_000;

/// The album being exported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExportOf {
    pub id: String,
    pub name: String,
    /// "146 pictures in 3 sessions".
    pub what: String,
    /// All its files, in bytes.
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportState {
    Choosing,
    /// The list is being made.
    Listing,
    /// Bytes of the ZIP so far.
    Zipping(u64),
    /// The names of the files saved.
    Ready(Vec<String>),
    /// The list wasn't made.
    ListFailed(String),
    /// The ZIP stopped; the list, if asked for, is already saved.
    ZipFailed,
}

impl ExportState {
    fn runs(&self) -> bool {
        matches!(self, Self::Listing | Self::Zipping(_))
    }
}

#[derive(Clone, Copy)]
pub struct Exporting {
    pub open: RwSignal<bool>,
    pub of: RwSignal<ExportOf>,
    pub pdf: RwSignal<bool>,
    /// File and album, rating, people, comments, photographer and date.
    pub columns: [RwSignal<bool>; 5],
    pub pictures: RwSignal<bool>,
    pub state: RwSignal<ExportState>,
    /// Which run this is: Stop moves it on, and the old one ends by itself.
    run: RwSignal<u32>,
}

impl Exporting {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(ExportOf::default()),
            pdf: RwSignal::new(false),
            columns: std::array::from_fn(|_| RwSignal::new(true)),
            pictures: RwSignal::new(false),
            state: RwSignal::new(ExportState::Choosing),
            run: RwSignal::new(0),
        }
    }

    /// Export pressed on an album. One still being prepared shows instead.
    pub fn show(&self, of: ExportOf) {
        if !self.state.with_untracked(ExportState::runs) {
            self.of.set(of);
            self.pdf.set(false);
            self.columns.iter().for_each(|c| c.set(true));
            self.pictures.set(false);
            self.state.set(ExportState::Choosing);
        }
        self.open.set(true);
    }

    pub fn stop(&self) {
        self.run.update(|r| *r += 1);
        self.state.set(ExportState::Choosing);
    }
}

/// The list's headings, each with its share of a page, and a row for each picture.
fn list(
    lang: Lang,
    album: &str,
    rows: &[ExportRow],
    columns: [bool; 5],
    pdf: bool,
) -> (Vec<(String, f64)>, Vec<Vec<String>>) {
    let head = |k: &str, share: f64| (t(lang, k, None), share);
    let [file, rating, people, comments, by] = columns;
    let sessions = rows.iter().any(|r| r.n.is_some());
    let mut heads = Vec::new();
    if file {
        heads.extend([head("mx-h-file", 2.9), head("mx-h-album", 1.9)]);
        if sessions {
            heads.push(head("mx-h-session", 0.9));
        }
    }
    if rating {
        heads.extend([head("mx-h-rating", 0.8), head("mx-h-hidden", 0.8)]);
    }
    if people {
        heads.push(head("mx-h-people", 2.0));
    }
    if comments {
        heads.push(head("mx-h-comments", 3.0));
    }
    if by {
        heads.extend([head("mx-h-by", 1.6), head("mx-h-date", 1.3)]);
    }
    // On a page each person has a line, so names in both scripts keep their order.
    let comma = match lang {
        _ if pdf => "\n",
        Lang::Ar => "، ",
        _ => ", ",
    };
    let rows = rows
        .iter()
        .map(|r| {
            let mut cells = Vec::new();
            if file {
                cells.extend([r.name.clone(), album.to_string()]);
                if sessions {
                    cells.push(r.n.map(|n| n.to_string()).unwrap_or_default());
                }
            }
            if rating {
                let hidden = r.hidden.then(|| t(lang, "aud-yes", None));
                cells.extend([
                    r.rating.clone().unwrap_or_default(),
                    hidden.unwrap_or_default(),
                ]);
            }
            if people {
                let names: Vec<_> = r.people.iter().map(|p| p.name.as_str()).collect();
                cells.push(names.join(comma));
            }
            if comments {
                let said: Vec<_> = r
                    .comments
                    .iter()
                    .map(|c| match &c.by {
                        Some(by) => format!("{by}: {}", c.body),
                        None => c.body.clone(),
                    })
                    .collect();
                cells.push(said.join("\n"));
            }
            if by {
                // A spreadsheet sorts and reads 2026-12-06; a page is for people.
                let day = match Day::parse(&r.day) {
                    Some(d) if pdf => d.format(lang),
                    _ => r.day.clone(),
                };
                cells.extend([r.by.clone().unwrap_or_default(), day]);
            }
            cells
        })
        .collect();
    (heads, rows)
}

/// As the other lists' CSV: a BOM so Excel reads Arabic. What people typed never starts a
/// formula.
pub(crate) fn csv(heads: &[(String, f64)], rows: &[Vec<String>]) -> String {
    let field = |s: &str| {
        let guard = if s.starts_with(['=', '+', '-', '@', '\t']) {
            "'"
        } else {
            ""
        };
        format!("\"{guard}{}\"", s.replace('"', "\"\""))
    };
    let line = |cells: &mut dyn Iterator<Item = &String>| {
        let cells: Vec<_> = cells.map(|c| field(c)).collect();
        format!("{}\r\n", cells.join(","))
    };
    let mut out = String::from("\u{feff}");
    out.push_str(&line(&mut heads.iter().map(|h| &h.0)));
    for r in rows {
        out.push_str(&line(&mut r.iter()));
    }
    out
}

/// Saves the table as a PDF or a CSV, named by its title and its line.
pub(crate) fn save_table(table: pdf::Table, as_pdf: bool) {
    leptos::task::spawn_local(async move {
        let (bytes, kind, end) = if as_pdf {
            let Some(bytes) = pdf::table(&table).await else {
                return;
            };
            (bytes, "application/pdf", "pdf")
        } else {
            let text = csv(&table.heads, &table.rows).into_bytes();
            (text, "text/csv;charset=utf-8", "csv")
        };
        let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(&bytes[..]));
        if let Some(b) = blob(&parts, kind) {
            save_blob(&b, &format!("{}, {}.{end}", table.title, table.line));
        }
    });
}

/// Bytes as a piece the browser keeps, out of the app's own memory.
pub(crate) fn made(bytes: &[u8], kind: &str) -> Option<web_sys::Blob> {
    blob(&js_sys::Array::of1(&js_sys::Uint8Array::from(bytes)), kind)
}
pub(crate) fn blob(parts: &js_sys::Array, kind: &str) -> Option<web_sys::Blob> {
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(kind);
    web_sys::Blob::new_with_u8_array_sequence_and_options(parts, &opts).ok()
}
fn piece(bytes: &[u8]) -> Option<web_sys::Blob> {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    blob(&parts, "")
}

/// One whole file: its parts and its checksum. Each part is asked for up to three times.
async fn fetch(
    ex: Exporting,
    run: u32,
    session: Signal<Option<Session>>,
    row: &ExportRow,
) -> Option<(Vec<web_sys::Blob>, u32)> {
    let supa = crate::session::supa()?;
    let (mut blobs, mut crc, mut at) = (Vec::new(), Crc::new(), 0);
    let mut url = None;
    let mut tries = 0;
    while at < row.size {
        if ex.run.get_untracked() != run {
            return None;
        }
        let to = (at + PART).min(row.size);
        let got = async {
            let from = match &url {
                Some(u) => String::clone(u),
                None => {
                    let s = session.get_untracked().ok_or(ErrorCode::A401)?;
                    supa.media_original(&s, &row.id).await?
                }
            };
            url = Some(from.clone());
            supa.media_part(&from, at, to).await
        }
        .await;
        match got {
            Ok(bytes) => {
                crc.add(&bytes);
                blobs.push(piece(&bytes)?);
                at = to;
                tries = 0;
                if ex.run.get_untracked() == run {
                    ex.state.update(|s| {
                        if let ExportState::Zipping(done) = s {
                            *done += bytes.len() as u64;
                        }
                    });
                }
            }
            Err(_) if tries < 2 => {
                tries += 1;
                url = None;
                pause(1500 * tries).await;
            }
            Err(_) => return None,
        }
    }
    Some((blobs, crc.end()))
}

pub(crate) async fn pause(ms: i32) {
    let p = js_sys::Promise::new(&mut |ok, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

/// Puts the pictures in one ZIP, or in several numbered ones when they are many; the names
/// saved, or nothing if it stopped.
async fn zip(
    ex: Exporting,
    run: u32,
    lang: Lang,
    session: Signal<Option<Session>>,
    name: &str,
    rows: &[ExportRow],
) -> Option<Vec<String>> {
    let several = rows.iter().map(|r| r.size).sum::<u64>() > ZIP_MOST;
    let mut saved = Vec::new();
    let mut taken = std::collections::HashSet::new();
    let (mut z, mut parts) = (Zip::default(), js_sys::Array::new());
    let mut save = |z: Zip, parts: js_sys::Array| {
        let end = piece(&z.end()?)?;
        parts.push(&end);
        let file = if several {
            format!("{name} {}.zip", saved.len() + 1)
        } else {
            format!("{name}.zip")
        };
        crate::screens::people::save_blob(&blob(&parts, "application/zip")?, &file);
        saved.push(file);
        Some(())
    };
    for few in rows.chunks(TOGETHER) {
        let got =
            futures_util::future::join_all(few.iter().map(|r| fetch(ex, run, session, r))).await;
        if ex.run.get_untracked() != run {
            return None;
        }
        for (r, file) in few.iter().zip(got) {
            let (blobs, crc) = file?;
            if z.size() > 0 && z.size() + r.size > ZIP_MOST {
                save(
                    std::mem::take(&mut z),
                    std::mem::replace(&mut parts, js_sys::Array::new()),
                )?;
            }
            let folder = r.n.map_or(String::new(), |n| {
                let mut a = FluentArgs::new();
                a.set("n", n);
                format!("{}/", clean(&t(lang, "md-session", Some(&a))))
            });
            let path = unlike(&mut taken, &folder, &clean(&r.name));
            let head = piece(&z.file(&path, crc, r.size, Day::parse(&r.day))?)?;
            parts.push(&head);
            blobs.iter().for_each(|b| {
                parts.push(b);
            });
        }
    }
    save(z, parts)?;
    Some(saved)
}

/// Export pressed: the list first, then the ZIP. Pressed again after the ZIP stopped, only
/// the ZIP is made again.
pub fn start(ex: Exporting, lang: Lang, session: Signal<Option<Session>>) {
    let listed = ex.state.with_untracked(|s| *s == ExportState::ZipFailed);
    let run = ex.run.get_untracked() + 1;
    ex.run.set(run);
    ex.state.set(ExportState::Listing);
    leptos::task::spawn_local(async move {
        let of = ex.of.get_untracked();
        let columns = ex.columns.map(|c| c.get_untracked());
        let as_pdf = ex.pdf.get_untracked();
        let name = clean(&of.name);
        let mut saved = Vec::new();
        let wants_list = columns.contains(&true);
        let list_name = format!("{name}.{}", if as_pdf { "pdf" } else { "csv" });

        let got = match (crate::session::supa(), session.get_untracked()) {
            (Some(supa), Some(s)) => supa.media_export(&s, &of.id).await,
            _ => Err(ErrorCode::D503),
        };
        if ex.run.get_untracked() != run {
            return;
        }
        let rows = match got {
            Ok(r) => r,
            Err(code) => {
                ex.state.set(if listed {
                    ExportState::ZipFailed
                } else {
                    ExportState::ListFailed(code.as_str().into())
                });
                ex.open.set(true);
                return;
            }
        };
        if wants_list {
            if !listed {
                let made = make_list(lang, &of, &rows, columns, as_pdf).await;
                if ex.run.get_untracked() != run {
                    return;
                }
                let Some(b) = made else {
                    ex.state.set(ExportState::ListFailed("F-500".into()));
                    ex.open.set(true);
                    return;
                };
                crate::screens::people::save_blob(&b, &list_name);
            }
            saved.push(list_name);
        }
        if ex.pictures.get_untracked() && !rows.is_empty() {
            ex.state.set(ExportState::Zipping(0));
            let zips = zip(ex, run, lang, session, &name, &rows).await;
            if ex.run.get_untracked() != run {
                return;
            }
            let Some(mut zips) = zips else {
                // It may have been closed; what stopped is said, not left for them to find.
                ex.state.set(ExportState::ZipFailed);
                ex.open.set(true);
                return;
            };
            zips.append(&mut saved);
            saved = zips;
        }
        ex.state.set(ExportState::Ready(saved));
    });
}

async fn make_list(
    lang: Lang,
    of: &ExportOf,
    rows: &[ExportRow],
    columns: [bool; 5],
    as_pdf: bool,
) -> Option<web_sys::Blob> {
    let (heads, rows) = list(lang, &of.name, rows, columns, as_pdf);
    let (bytes, kind) = if as_pdf {
        let table = pdf::Table {
            title: of.name.clone(),
            line: of.what.clone(),
            heads,
            rows,
            rtl: lang == Lang::Ar,
            ..Default::default()
        };
        (pdf::table(&table).await?, "application/pdf")
    } else {
        (csv(&heads, &rows).into_bytes(), "text/csv;charset=utf-8")
    };
    blob(
        &js_sys::Array::of1(&js_sys::Uint8Array::from(&bytes[..])),
        kind,
    )
}

/// "212" of "640 MB", in the total's unit.
fn progress(lang: Lang, done: u64, total: u64) -> String {
    let total = total.max(done);
    let n = if total >= 1_000_000_000 {
        let s = format!("{:.1}", done as f64 / 1e9);
        if lang == Lang::Fr {
            s.replace('.', ",")
        } else {
            s
        }
    } else {
        format!("{:.0}", done as f64 / 1e6)
    };
    let mut a = FluentArgs::new();
    a.set("done", n);
    a.set("total", size_text(lang, total, true));
    t(lang, "mx-preparing", Some(&a))
}

#[component]
pub fn MediaExport(ex: Exporting, on_start: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let runs = Memo::new(move |_| ex.state.with(ExportState::runs));
    let ready = Memo::new(move |_| ex.state.with(|s| matches!(s, ExportState::Ready(_))));
    // While it runs, and once it is saved, what was chosen stays as it was.
    let fixed = Signal::derive(move || runs.get() || ready.get());
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", ex.of.with(|o| o.name.clone()));
        t(ui.lang.get(), "mx-title", Some(&a))
    });
    let format = move |pdf: bool, label: &'static str| {
        view! {
            <button type="button" class="pq-segment t-label" disabled=move || fixed.get()
                aria-selected=move || if ex.pdf.get() == pdf { "true" } else { "false" }
                on:click=move |_| ex.pdf.set(pdf)>{label}</button>
        }
    };
    let option = move |on: RwSignal<bool>, label: Signal<String>| {
        view! {
            <div class="mx-option">
                <Checkbox checked=on label=label disabled=fixed />
                <span class="t-body">{label}</span>
            </div>
        }
    };
    let zip_label = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("size", size_text(lang, ex.of.with(|o| o.size), true));
        t(lang, "mx-pictures", Some(&a))
    });
    let message = move || {
        let lang = ui.lang.get();
        let with = |k: &str, name: &str, v: String| {
            let mut a = FluentArgs::new();
            a.set(name.to_string(), v);
            t(lang, k, Some(&a))
        };
        match ex.state.get() {
            ExportState::Choosing => ex
                .pictures
                .get()
                .then(|| view! { <p class="t-caption mx-note">{tr("mx-drive")}</p> }.into_any()),
            ExportState::Listing => None,
            ExportState::Zipping(done) => Some(
                view! { <StatusTag icon=Icon::Alert text=progress(lang, done, ex.of.with(|o| o.size)) /> }
                    .into_any(),
            ),
            ExportState::Ready(names) => {
                let mut a = FluentArgs::new();
                a.set("n", names.len());
                let last = names.last().cloned().unwrap_or_default();
                let first = names[..names.len().saturating_sub(1)].join(if lang == Lang::Ar { "، " } else { ", " });
                a.set("first", first);
                a.set("last", last);
                Some(view! { <StatusTag tone=Tone::Success text=t(lang, "mx-ready", Some(&a)) /> }.into_any())
            }
            ExportState::ListFailed(code) => Some(
                view! { <StatusTag tone=Tone::Error text=with("mx-list-failed", "code", code) /> }.into_any(),
            ),
            ExportState::ZipFailed => {
                Some(view! { <StatusTag tone=Tone::Error text=t(lang, "mx-zip-failed", None) /> }.into_any())
            }
        }
    };
    let nothing = Signal::derive(move || !ex.pictures.get() && ex.columns.iter().all(|c| !c.get()));
    let close = Callback::new(move |_| ex.open.set(false));
    let actions = move || {
        let failed = ex
            .state
            .with(|s| matches!(s, ExportState::ListFailed(_) | ExportState::ZipFailed));
        if ready.get() {
            return view! { <Button label=tr("mu-done") on_click=close /> }.into_any();
        }
        if runs.get() {
            return view! {
                <Button label=tr("mx-stop") kind=ButtonKind::Quiet on_click=Callback::new(move |_| ex.stop()) />
                <Button label=tr("md-export") busy=true />
            }
            .into_any();
        }
        view! {
            <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=close />
            <Button label=tr(if failed { "me-retry" } else { "md-export" }) disabled=nothing on_click=on_start />
        }
        .into_any()
    };
    view! {
        <Sheet open=ex.open title=title form=true wide=true
            actions=Box::new(move || view! { {actions} }.into_any())>
            <p class="t-body mx-what">{move || ex.of.with(|o| o.what.clone())}</p>
            <div class="pq-segments mx-formats">{format(false, "CSV")}{format(true, "PDF")}</div>
            {["mx-file", "mx-rating", "mx-people", "mx-comments", "mx-by"]
                .into_iter()
                .zip(ex.columns)
                .map(|(k, on)| option(on, tr(k)))
                .collect_view()}
            {option(ex.pictures, zip_label)}
            <div class="mx-message" role="status">{message}</div>
        </Sheet>
    }
}

/// Debug pages: Figma's states, at `#media-export{,pictures,zip,ready,error,list}`; Export
/// there saves a list of made-up pictures.
#[cfg(debug_assertions)]
pub(crate) fn debug_export(state: &str, lang: Lang) -> Exporting {
    let ex = Exporting::new();
    let Some(state) = state.strip_prefix("export") else {
        return ex;
    };
    ex.show(ExportOf {
        id: "e".into(),
        name: "Embedded Systems".into(),
        what: crate::screens::media::what_in(lang, 146, 0, 3),
        size: 640_000_000,
    });
    ex.pictures.set(!state.is_empty());
    ex.state.set(match state {
        "zip" => ExportState::Zipping(212_000_000),
        "ready" => ExportState::Ready(vec![
            "Embedded Systems.zip".into(),
            "Embedded Systems.csv".into(),
        ]),
        "error" => ExportState::ZipFailed,
        "list" => ExportState::ListFailed("D-503".into()),
        _ => ExportState::Choosing,
    });
    ex
}

#[cfg(debug_assertions)]
pub(crate) fn debug_start(ex: Exporting, lang: Lang) {
    use wameedh_supa::media::{Comment, Tagged};
    leptos::task::spawn_local(async move {
        let rows: Vec<_> = (1..=60)
            .map(|i| ExportRow {
                id: i.to_string(),
                kind: "picture".into(),
                name: format!("IMG_20261206_{i:04}.jpg"),
                size: 4_000_000,
                n: Some(1 + i / 25),
                rating: (i % 3 == 0).then(|| "A".into()),
                hidden: i % 9 == 0,
                people: ["Amina Belkacem", "يوسف حمدي", "Mahdi Zerrouki"][..(i % 4) as usize]
                    .iter()
                    .map(|n| Tagged {
                        id: String::new(),
                        name: (*n).into(),
                        no_posts: false,
                    })
                    .collect(),
                by: Some("Rania Saadi".into()),
                day: "2026-12-06".into(),
                comments: (0..i % 3)
                    .map(|_| Comment {
                        by: Some("Lina".into()),
                        at: String::new(),
                        body: "Good for the cover, crop the right side. جيدة للغلاف".into(),
                    })
                    .collect(),
            })
            .collect();
        let as_pdf = ex.pdf.get_untracked();
        let columns = ex.columns.map(|c| c.get_untracked());
        let of = ex.of.get_untracked();
        if let Some(b) = make_list(lang, &of, &rows, columns, as_pdf).await {
            let name = if as_pdf {
                "Embedded Systems.pdf"
            } else {
                "Embedded Systems.csv"
            };
            crate::screens::people::save_blob(&b, name);
            ex.state.set(ExportState::Ready(vec![name.into()]));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rows() -> Vec<ExportRow> {
        serde_json::from_value(serde_json::json!([
            { "id": "1", "kind": "picture", "name": "=a\".jpg", "size": 10, "n": 2, "rating": "A",
              "people": [{ "id": "p", "name": "Amina" }, { "id": "q", "name": "Mahdi" }],
              "by": "Rania", "day": "2026-12-06",
              "comments": [{ "by": "Lina", "at": "2026-12-06T10:00:00Z", "body": "Cover" }] },
            { "id": "2", "kind": "video", "name": "b.mp4", "size": 20, "hidden": true, "day": "2026-12-07" }
        ]))
        .unwrap()
    }

    #[test]
    fn only_the_columns_ticked() {
        let (heads, r) = list(Lang::En, "Embedded Systems", &rows(), [true; 5], false);
        assert_eq!(heads.len(), 9);
        assert_eq!(
            r[0][2..],
            [
                "2",
                "A",
                "",
                "Amina, Mahdi",
                "Lina: Cover",
                "Rania",
                "2026-12-06"
            ]
        );
        assert_eq!(r[1][2..], ["", "", "Yes", "", "", "", "2026-12-07"]);
        let (heads, r) = list(
            Lang::En,
            "",
            &rows(),
            [false, true, false, false, false],
            true,
        );
        assert_eq!((heads.len(), r[0].len()), (2, 2));
        let (_, r) = list(
            Lang::En,
            "",
            &rows(),
            [false, false, false, false, true],
            true,
        );
        assert_eq!(r[0][1], "6 Dec 2026");
    }

    #[test]
    fn a_name_never_starts_a_formula() {
        let (heads, r) = list(
            Lang::En,
            "E",
            &rows(),
            [true, false, false, false, false],
            false,
        );
        let out = csv(&heads, &r);
        assert!(out.contains("\"'=a\"\".jpg\",\"E\",\"2\"\r\n"), "{out}");
    }

    #[test]
    fn how_far_in_the_totals_unit() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        assert!(plain(progress(Lang::En, 212_000_000, 640_000_000)).contains("212 of 640 MB"));
        assert!(plain(progress(Lang::Fr, 212_000_000, 1_400_000_000)).contains("0,2 sur 1,4 Go"));
    }
}
