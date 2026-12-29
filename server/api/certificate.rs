//! /api/certificate: the certificate designs (P4.01). The only function that draws, so the
//! only one that carries Typst (`draw/`); its files keep the Drive's usual three steps.
//!
//! POST, signed in with the power to change designs:
//! - `{ "do": "start", "what": "design" | "font" | "image", "name", "size", "workshop",
//!   "design" }`: a one-time link to send the file straight to the Drive, `{ "upload_url" }`.
//!   A design and an image are a PDF, PNG, JPG or SVG up to 20 MB (an image no PDF), a font a
//!   TTF, OTF, WOFF or WOFF2 up to 10 MB (F-415, F-413). `workshop`: the new design is that
//!   workshop's. `design`: this page takes that one's place, under the same zones.
//! - `{ "do": "finish", "drive_id", "called", "fitted" }`: records it. Answers `{ "design" }`,
//!   `{ "font" }` or `{ "image" }`; a design that isn't A4 landscape is not recorded and
//!   answers `{ "not_a4": [width, height] }`: finish again with `fitted` to put it whole
//!   inside A4 (F-422 on the screen), or leave it.
//! - `{ "do": "leave", "drive_id" }`: an upload given up goes to the trash.
//!
//! GET, signed in and seeing designs: `?design=<id>` the picture of a design's page,
//! `?image=<id>` an image zone's picture, `?font=<id>` a font's file. For whoever confirms a
//! certificate, and for its own person once they were given it: `?certificate=<id>` its PDF
//! (P4.02, P4.06), `?picture=<id>` the same page as a picture.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_draw::{
    Certificate, Kind, Page, Picture, STANDARD, Words, edge_colour, is_a4, page_picture, read_font,
    size_of, small_picture,
};
use wameedh_server::contacts::file_name;
use wameedh_server::drive::Drive;
use wameedh_server::photo::is_uuid;
use wameedh_server::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE, bytes_response,
    file_response, http, json_response, origin_of, query_param, read_json, serve, signed_in,
    stream_response,
};
use wameedh_words::certificate::say;
use wameedh_words::{Lang, date::Day};

const PURPOSE: &str = "certificate";
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
const PAGE_LIMIT: u64 = 20_000_000;
const FONT_LIMIT: u64 = 10_000_000;
/// The picture the app shows: twice the widest it is drawn.
const WIDE: u32 = 1600;
const GONE: Fail = Fail::new(404, "W-404");

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
enum Ask {
    Start(Start),
    Finish {
        drive_id: String,
        #[serde(default)]
        called: String,
        #[serde(default)]
        fitted: bool,
    },
    Leave {
        drive_id: String,
    },
}

#[derive(Deserialize)]
struct Start {
    what: What,
    name: String,
    size: u64,
    workshop: Option<String>,
    design: Option<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum What {
    Design,
    Font,
    Image,
}

impl What {
    fn word(self) -> &'static str {
        match self {
            What::Design => "design",
            What::Font => "font",
            What::Image => "image",
        }
    }

    /// The type a file is kept under, by its ending: browsers name fonts and SVGs differently.
    fn accepts(self, name: &str, size: u64) -> Result<&'static str, Fail> {
        let end = name.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase());
        let mime = match (self, end.as_deref().unwrap_or_default()) {
            (What::Design, "pdf") => "application/pdf",
            (What::Design | What::Image, "png") => "image/png",
            (What::Design | What::Image, "jpg" | "jpeg") => "image/jpeg",
            (What::Design | What::Image, "svg") => "image/svg+xml",
            (What::Font, "ttf") => "font/ttf",
            (What::Font, "otf") => "font/otf",
            (What::Font, "woff") => "font/woff",
            (What::Font, "woff2") => "font/woff2",
            _ => return Err(WRONG_TYPE),
        };
        let limit = if self == What::Font {
            FONT_LIMIT
        } else {
            PAGE_LIMIT
        };
        if size == 0 || size > limit {
            return Err(TOO_BIG);
        }
        Ok(mime)
    }
}

async fn ask(db: &Service, what: &str, body: Value) -> Result<Value, Fail> {
    let path = format!("rpc/{what}");
    db.json(db.request(reqwest::Method::POST, &path).json(&body))
        .await
}

async fn may_edit(db: &Service, person: &str) -> Result<(), Fail> {
    let v = ask(db, "edits_certificate_designs", json!({ "viewer": person })).await?;
    if v == Value::Bool(true) {
        Ok(())
    } else {
        Err(NOT_ALLOWED)
    }
}

/// Drawing takes the processor for a while: not on the thread that answers.
async fn draw<T: Send + 'static>(
    what: impl FnOnce() -> Result<T, wameedh_draw::CantDraw> + Send + 'static,
) -> Result<T, Fail> {
    tokio::task::spawn_blocking(what)
        .await
        .map_err(|_| WRONG_TYPE)?
        .map_err(|_| WRONG_TYPE)
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    let origin = origin_of(&req);
    let client = http();
    let person = signed_in(&req, &client).await?;
    let db = Service::new(&client)?;
    if req.method() == "GET" {
        for as_pdf in [true, false] {
            let key = if as_pdf { "certificate" } else { "picture" };
            let Some(id) = query_param(&req, key) else {
                continue;
            };
            if !is_uuid(&id) {
                return Err(BAD_REQUEST);
            }
            let of = json!({ "viewer": person, "certificate": id });
            let told = ask(&db, "certificate_to_draw", of).await?;
            if told.is_null() {
                return Err(GONE);
            }
            let drive = Drive::connect(&client).await?;
            let one = one_certificate(&drive, &told).await?;
            let answer = if as_pdf {
                let name = file_name(&format!("{} {}.pdf", one.words.name, one.words.code));
                let bytes = draw(move || one.pdf()).await?;
                file_response(bytes, "application/pdf", &name, origin.as_deref())
            } else {
                let bytes = draw(move || one.picture(WIDE)).await?;
                bytes_response(bytes, "image/jpeg", origin.as_deref())
            };
            return answer.map_err(|_| SERVER);
        }
        let of = ["design", "font", "image"]
            .into_iter()
            .find_map(|k| query_param(&req, k).map(|id| (k, id)));
        let (part, id) = of.filter(|(_, id)| is_uuid(id)).ok_or(BAD_REQUEST)?;
        let f = ask(
            &db,
            "certificate_part",
            json!({ "viewer": person, "part": part, "id": id }),
        )
        .await?;
        let file = f["thumb"].as_str().or(f["file"].as_str()).ok_or(GONE)?;
        let from = Drive::connect(&client).await?.open(file, None).await?;
        return stream_response(from, None, origin.as_deref()).map_err(|_| SERVER);
    }
    if req.method() != "POST" {
        return Err(BAD_REQUEST);
    }
    let asked: Ask = read_json(req).await?;
    may_edit(&db, &person).await?;
    let drive = Drive::connect(&client).await?;
    let v = match asked {
        Ask::Start(s) => start(&drive, &person, &s, origin.as_deref()).await?,
        Ask::Leave { drive_id } => {
            drive.discard(&db, &person, &drive_id).await;
            json!({})
        }
        Ask::Finish {
            drive_id,
            called,
            fitted,
        } => {
            let v = finish(&drive, &db, &person, &drive_id, &called, fitted).await;
            // Refused for good, it isn't left on the Drive.
            if v.as_ref().is_err_and(|e| (400..500).contains(&e.status)) {
                drive.discard(&db, &person, &drive_id).await;
            }
            v?
        }
    };
    json_response(200, v, origin.as_deref()).map_err(|_| SERVER)
}

/// One person's certificate, with the files it is drawn from. A font or a picture that can't
/// be read stops it: a certificate isn't printed without a part of itself.
async fn one_certificate(drive: &Drive, told: &Value) -> Result<Certificate, Fail> {
    let shown = &told["shown"];
    let word = |k: &str| shown[k].as_str().unwrap_or_default().to_string();
    let page = async {
        let Some(file) = told["page"]["file"].as_str() else {
            return Ok(None);
        };
        let kind = told["page"]["mime"].as_str().and_then(Kind::of);
        Ok::<_, Fail>(Some(Page {
            picture: Picture {
                kind: kind.ok_or(WRONG_TYPE)?,
                bytes: drive.download(file).await?,
            },
            fitted: told["page"]["fitted"] == true,
            paper: told["page"]["paper"].as_str().map(str::to_string),
        }))
    };
    let each = |key: &str| told[key].as_array().cloned().unwrap_or_default();
    let fonts = futures_util::future::try_join_all(each("fonts").into_iter().map(|f| async move {
        let bytes = drive.download(f["file"].as_str().ok_or(GONE)?).await?;
        let font = read_font(&bytes).map_err(|_| WRONG_TYPE)?;
        Ok::<_, Fail>((f["id"].as_str().unwrap_or_default().to_string(), font))
    }));
    let images =
        futures_util::future::try_join_all(each("images").into_iter().map(|f| async move {
            let picture = Picture {
                kind: f["mime"].as_str().and_then(Kind::of).ok_or(WRONG_TYPE)?,
                bytes: drive.download(f["file"].as_str().ok_or(GONE)?).await?,
            };
            Ok::<_, Fail>((f["id"].as_str().unwrap_or_default().to_string(), picture))
        }));
    let (page, fonts, images) = futures_util::try_join!(page, fonts, images)?;
    // A design whose zones aren't placed yet has none: the page goes out as it was uploaded.
    let mut layout = match &shown["layout"] {
        Value::Null => serde_json::from_str::<Value>(STANDARD).map_err(|_| SERVER)?,
        l => l.clone(),
    };
    if let Some(line) = shown["line"].as_str() {
        say(&mut layout, line);
    }
    let name = word("name");
    let code = told["code"].as_str().unwrap_or_default().to_string();
    let month = Day::parse(&format!("{}-01", word("month")));
    Ok(Certificate {
        page,
        layout: serde_json::from_value(layout).map_err(|_| SERVER)?,
        words: Words {
            first_name: name.split(' ').next().unwrap_or_default().to_string(),
            name,
            workshop: word("about"),
            month: month.map_or_else(String::new, |d| d.month_year(Lang::En)),
            role: word("role"),
            team: String::new(),
            president: word("president"),
            link: wameedh_words::certificate::check_link(&code),
            code,
        },
        fonts,
        images,
    })
}

async fn start(
    drive: &Drive,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let mime = s.what.accepts(&s.name, s.size)?;
    let mut props = json!({ "person": person, "purpose": PURPOSE, "what": s.what.word() });
    for (key, id) in [("workshop", &s.workshop), ("in_place_of", &s.design)] {
        if let Some(id) = id {
            if !is_uuid(id) {
                return Err(BAD_REQUEST);
            }
            props[key] = json!(id);
        }
    }
    let folder = drive.folder(&folder_of(s.what)).await?;
    let link = drive
        .upload_link(&file_name(&s.name), mime, s.size, &folder, props, origin)
        .await?;
    Ok(json!({ "upload_url": link }))
}

fn folder_of(what: What) -> [&'static str; 3] {
    let last = match what {
        What::Design => "Designs",
        What::Font => "Fonts",
        What::Image => "Pictures on designs",
    };
    ["Wameedh app", "Certificates", last]
}

async fn finish(
    drive: &Drive,
    db: &Service,
    person: &str,
    drive_id: &str,
    called: &str,
    fitted: bool,
) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let what = match file.prop("what") {
        Some("design") => What::Design,
        Some("font") => What::Font,
        Some("image") => What::Image,
        _ => return Err(NOT_ALLOWED),
    };
    let mime = what.accepts(&file.name, file.size())?;
    let bytes = drive.download(&file.id).await?;
    let mut record =
        json!({ "drive_id": file.id, "name": file.name, "mime": mime, "size": file.size() });
    if what == What::Font {
        let font = draw(move || read_font(&bytes)).await?;
        let v = ask(
            db,
            "certificate_font_add",
            json!({ "viewer": person, "family": font.family, "weight": font.weight,
                "italic": font.italic, "file": record }),
        )
        .await?;
        let id = v["font"].as_str().ok_or(NOT_ALLOWED)?;
        trash(drive, &v["old"]).await;
        return Ok(json!({ "font": id }));
    }
    let picture = Picture {
        kind: Kind::of(mime).ok_or(WRONG_TYPE)?,
        bytes,
    };
    let folder = drive.folder(&folder_of(what)).await?;
    let copy_props = json!({ "purpose": PURPOSE, "copy_of": file.id });
    if what == What::Image {
        let (small, kind) = draw(move || small_picture(&picture, 800)).await?;
        let name = format!("{} (small)", file.name);
        record["thumb"] = json!(
            drive
                .upload_small(&name, kind, &folder, copy_props, small)
                .await?
        );
        let v = ask(
            db,
            "certificate_image_add",
            json!({ "viewer": person, "file": record }),
        )
        .await?;
        return Ok(json!({ "image": v.as_str().ok_or(NOT_ALLOWED)? }));
    }
    let measured = picture.clone();
    let (width, height) = draw(move || size_of(&measured)).await?;
    let a4 = is_a4(width, height);
    if !a4 && !fitted {
        return Ok(json!({ "not_a4": [width, height] }));
    }
    let (small, paper) = draw(move || {
        let paper = (!a4).then(|| edge_colour(&picture)).transpose()?;
        let page = Page {
            picture,
            fitted: !a4,
            paper: paper.clone(),
        };
        Ok((page_picture(&page, WIDE)?, paper))
    })
    .await?;
    let name = format!("{} (picture).jpg", file.name);
    record["thumb"] = json!(
        drive
            .upload_small(&name, "image/jpeg", &folder, copy_props, small)
            .await?
    );
    record["width"] = json!(width);
    record["height"] = json!(height);
    record["fitted"] = json!(!a4);
    record["paper"] = json!(paper);
    // Its own name to begin with: what the file is called.
    let own = file
        .name
        .rsplit_once('.')
        .map_or(file.name.as_str(), |n| n.0);
    let called: String = match called.trim() {
        "" => own,
        c => c,
    }
    .chars()
    .take(120)
    .collect();
    let v = ask(
        db,
        "certificate_design_add",
        json!({ "viewer": person, "name": called, "file": record,
            "workshop": file.prop("workshop"), "design": file.prop("in_place_of") }),
    )
    .await?;
    let id = v["design"].as_str().ok_or(NOT_ALLOWED)?;
    trash(drive, &v["old"]).await;
    Ok(json!({ "design": id }))
}

/// What a new page or font replaced.
async fn trash(drive: &Drive, old: &Value) {
    let ids = old
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str);
    futures_util::future::join_all(ids.map(|id| drive.trash(id))).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_file_has_its_types_and_its_limit() {
        assert_eq!(
            What::Design.accepts("A.PDF", 20_000_000),
            Ok("application/pdf")
        );
        assert_eq!(What::Design.accepts("a.svg", 9), Ok("image/svg+xml"));
        assert_eq!(What::Design.accepts("a.psd", 9), Err(WRONG_TYPE));
        assert_eq!(What::Design.accepts("a.pdf", 20_000_001), Err(TOO_BIG));
        assert_eq!(What::Image.accepts("a.pdf", 9), Err(WRONG_TYPE));
        assert_eq!(What::Font.accepts("Amiri-Regular.ttf", 9), Ok("font/ttf"));
        assert_eq!(What::Font.accepts("a.ttf", 10_000_001), Err(TOO_BIG));
        assert_eq!(What::Font.accepts("noending", 9), Err(WRONG_TYPE));
    }

    #[test]
    fn what_the_app_asks_is_read() {
        let a: Ask = serde_json::from_str(
            r#"{"do": "start", "what": "design", "name": "a.pdf", "size": 5}"#,
        )
        .unwrap();
        assert!(matches!(a, Ask::Start(s) if s.what == What::Design && s.workshop.is_none()));
        let f: Ask = serde_json::from_str(r#"{"do": "finish", "drive_id": "x"}"#).unwrap();
        assert!(matches!(f, Ask::Finish { fitted: false, .. }));
    }
}
