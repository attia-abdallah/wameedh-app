//! Google Drive as wameedhapp@gmail.com, with the `drive.file` scope only: the app sees
//! and changes only the files it created itself (decided 10 Dec).
//!
//! Folders follow docs/decisions/2026-12-12-drive-layout.md. Uploads go from the phone
//! straight to Drive through a one-time resumable link made here, so big files never
//! pass through Vercel (4.5 MB body limit); the link is made with the app's origin so
//! the browser may use it.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{DRIVE_FULL, Fail, SERVER, UNREACHABLE};

const API: &str = "https://www.googleapis.com/drive/v3";
const UPLOAD: &str = "https://www.googleapis.com/upload/drive/v3";
const FOLDER: &str = "application/vnd.google-apps.folder";

pub struct Drive {
    token: String,
    client: reqwest::Client,
    /// The folders of "Deleted media" found or made so far, by section and month.
    deleted: tokio::sync::Mutex<HashMap<String, String>>,
}

/// A file as Drive describes it.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DriveFile {
    pub id: String,
    pub name: String,
    pub mime_type: String,
    #[serde(default)]
    pub size: Option<String>,
    #[serde(default)]
    pub app_properties: Option<HashMap<String, String>>,
}

impl DriveFile {
    pub fn size(&self) -> u64 {
        self.size
            .as_deref()
            .and_then(|s| s.parse().ok())
            .unwrap_or(0)
    }
    pub fn prop(&self, key: &str) -> Option<&str> {
        self.app_properties.as_ref()?.get(key).map(String::as_str)
    }
}

fn env(name: &str) -> Result<String, Fail> {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or(SERVER)
}

/// Google's answer when the Drive is full, or anything else it refused.
async fn check(res: reqwest::Response) -> Result<reqwest::Response, Fail> {
    if res.status().is_success() {
        return Ok(res);
    }
    let body = res.text().await.unwrap_or_default();
    if body.contains("storageQuotaExceeded") || body.contains("quotaExceeded") {
        Err(DRIVE_FULL)
    } else {
        eprintln!("drive: {body}");
        Err(Fail::new(502, "F-502"))
    }
}

impl Drive {
    /// A fresh access token from the refresh token (they last an hour; a function lives
    /// shorter than that, so none is kept).
    pub async fn connect(client: &reqwest::Client) -> Result<Self, Fail> {
        #[derive(Deserialize)]
        struct Token {
            access_token: String,
        }
        let res = client
            .post("https://oauth2.googleapis.com/token")
            .form(&[
                ("client_id", env("GOOGLE_CLIENT_ID")?),
                ("client_secret", env("GOOGLE_CLIENT_SECRET")?),
                ("refresh_token", env("GOOGLE_DRIVE_REFRESH_TOKEN")?),
                ("grant_type", "refresh_token".to_string()),
            ])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        if !res.status().is_success() {
            eprintln!("drive token: {}", res.text().await.unwrap_or_default());
            return Err(Fail::new(502, "F-502"));
        }
        let t: Token = res.json().await.map_err(|_| SERVER)?;
        Ok(Self {
            token: t.access_token,
            client: client.clone(),
            deleted: Default::default(),
        })
    }

    /// The folder at this path from the top of the app's Drive, made when missing.
    pub async fn folder(&self, path: &[&str]) -> Result<String, Fail> {
        self.folder_in("root", path).await
    }

    /// The folder of one workshop, found by its id (written on the folder), never by its
    /// name: two could share one, and names change. Made when missing.
    pub async fn workshop_folder(&self, workshop: &str, name: &str) -> Result<String, Fail> {
        let parent = self.folder(&["Wameedh app", "Workshops"]).await?;
        self.own_folder(&parent, "workshop", workshop, name).await
    }

    /// The folder in `parent` that carries this id under `key`, made when missing.
    pub async fn own_folder(
        &self,
        parent: &str,
        key: &str,
        id: &str,
        name: &str,
    ) -> Result<String, Fail> {
        let q = format!(
            "appProperties has {{ key='{key}' and value='{id}' }} and mimeType = '{FOLDER}' and '{parent}' in parents and trashed = false"
        );
        let found: Value = check(
            self.client
                .get(format!("{API}/files"))
                .bearer_auth(&self.token)
                .query(&[
                    ("q", q.as_str()),
                    ("fields", "files(id)"),
                    ("pageSize", "1"),
                ])
                .send()
                .await
                .map_err(|_| UNREACHABLE)?,
        )
        .await?
        .json()
        .await
        .map_err(|_| SERVER)?;
        if let Some(id) = found["files"][0]["id"].as_str() {
            return Ok(id.to_string());
        }
        let made: Value = check(
            self.client
                .post(format!("{API}/files"))
                .bearer_auth(&self.token)
                .query(&[("fields", "id")])
                .json(&json!({
                    "name": name, "mimeType": FOLDER, "parents": [parent],
                    "appProperties": { key: id },
                }))
                .send()
                .await
                .map_err(|_| UNREACHABLE)?,
        )
        .await?
        .json()
        .await
        .map_err(|_| SERVER)?;
        made["id"].as_str().map(str::to_string).ok_or(SERVER)
    }

    /// The folder at this path from `parent`, made when missing.
    pub async fn folder_in(&self, parent: &str, path: &[&str]) -> Result<String, Fail> {
        let mut parent = parent.to_string();
        for name in path {
            let q = format!(
                "name = '{}' and mimeType = '{FOLDER}' and '{parent}' in parents and trashed = false",
                name.replace('\'', "\\'")
            );
            let found: Value = check(
                self.client
                    .get(format!("{API}/files"))
                    .bearer_auth(&self.token)
                    .query(&[
                        ("q", q.as_str()),
                        ("fields", "files(id)"),
                        ("pageSize", "1"),
                    ])
                    .send()
                    .await
                    .map_err(|_| UNREACHABLE)?,
            )
            .await?
            .json()
            .await
            .map_err(|_| SERVER)?;
            parent = match found["files"][0]["id"].as_str() {
                Some(id) => id.to_string(),
                None => {
                    let made: Value = check(
                        self.client
                            .post(format!("{API}/files"))
                            .bearer_auth(&self.token)
                            .query(&[("fields", "id")])
                            .json(&json!({ "name": name, "mimeType": FOLDER, "parents": [parent] }))
                            .send()
                            .await
                            .map_err(|_| UNREACHABLE)?,
                    )
                    .await?
                    .json()
                    .await
                    .map_err(|_| SERVER)?;
                    made["id"].as_str().ok_or(SERVER)?.to_string()
                }
            };
        }
        Ok(parent)
    }

    /// A one-time resumable upload link for one file. `origin` is the app's, so the
    /// browser may send the file to Drive from there.
    pub async fn upload_link(
        &self,
        name: &str,
        mime: &str,
        size: u64,
        parent: &str,
        props: Value,
        origin: Option<&str>,
    ) -> Result<String, Fail> {
        let mut b = self
            .client
            .post(format!("{UPLOAD}/files"))
            .bearer_auth(&self.token)
            .query(&[("uploadType", "resumable")])
            .header("X-Upload-Content-Type", mime)
            .header("X-Upload-Content-Length", size.to_string())
            .json(&json!({ "name": name, "parents": [parent], "appProperties": props }));
        if let Some(o) = origin {
            b = b.header("Origin", o);
        }
        let res = check(b.send().await.map_err(|_| UNREACHABLE)?).await?;
        res.headers()
            .get("location")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
            .ok_or(SERVER)
    }

    /// How full the club Drive is, in bytes (P5.14); no limit when Google gives none.
    pub async fn storage(&self) -> Result<(u64, Option<u64>), Fail> {
        let res = self
            .client
            .get(format!("{API}/about"))
            .bearer_auth(&self.token)
            .query(&[("fields", "storageQuota(limit,usage)")])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        let v: Value = check(res).await?.json().await.map_err(|_| SERVER)?;
        let bytes = |k: &str| {
            v["storageQuota"][k]
                .as_str()
                .and_then(|s| s.parse::<u64>().ok())
        };
        Ok((bytes("usage").ok_or(SERVER)?, bytes("limit")))
    }

    pub async fn describe(&self, id: &str) -> Result<DriveFile, Fail> {
        let res = self
            .client
            .get(format!("{API}/files/{}", urlencode(id)))
            .bearer_auth(&self.token)
            .query(&[("fields", "id,name,mimeType,size,appProperties")])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        if res.status().as_u16() == 404 {
            return Err(crate::NOT_ALLOWED);
        }
        check(res).await?.json().await.map_err(|_| SERVER)
    }

    /// Drive's own preview of a file (it knows HEIC and videos), once it has made one.
    pub async fn preview(&self, id: &str, side: u32) -> Option<Vec<u8>> {
        let v: Value = self
            .client
            .get(format!("{API}/files/{}", urlencode(id)))
            .bearer_auth(&self.token)
            .query(&[("fields", "thumbnailLink")])
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        // ".../name=s220": the number is the longest side.
        let link = v["thumbnailLink"].as_str()?;
        let link = link.rsplit_once("=s").map_or(link, |(l, _)| l);
        let res = self
            .client
            .get(format!("{link}=s{side}"))
            .bearer_auth(&self.token)
            .send()
            .await
            .ok()?;
        if !res.status().is_success() {
            return None;
        }
        Some(res.bytes().await.ok()?.to_vec())
    }

    /// A file as Drive sends it, whole or the part asked for ("bytes=0-1023"), not read yet.
    pub async fn open(&self, id: &str, range: Option<&str>) -> Result<reqwest::Response, Fail> {
        let mut b = self
            .client
            .get(format!("{API}/files/{}", urlencode(id)))
            .bearer_auth(&self.token)
            .query(&[("alt", "media")]);
        if let Some(r) = range {
            b = b.header("Range", r);
        }
        let res = b.send().await.map_err(|_| UNREACHABLE)?;
        if res.status().as_u16() == 416 {
            return Err(Fail::new(416, "F-502"));
        }
        check(res).await
    }

    pub async fn download(&self, id: &str) -> Result<Vec<u8>, Fail> {
        let res = self
            .client
            .get(format!("{API}/files/{}", urlencode(id)))
            .bearer_auth(&self.token)
            .query(&[("alt", "media")])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        Ok(check(res)
            .await?
            .bytes()
            .await
            .map_err(|_| UNREACHABLE)?
            .to_vec())
    }

    /// A small file uploaded in one request (the 256 px copies).
    pub async fn upload_small(
        &self,
        name: &str,
        mime: &str,
        parent: &str,
        props: Value,
        bytes: Vec<u8>,
    ) -> Result<String, Fail> {
        let boundary = "wameedh-part-7f3a9c";
        let meta = json!({ "name": name, "parents": [parent], "appProperties": props }).to_string();
        let mut body = Vec::with_capacity(bytes.len() + meta.len() + 256);
        body.extend_from_slice(
            format!("--{boundary}\r\nContent-Type: application/json; charset=UTF-8\r\n\r\n{meta}\r\n--{boundary}\r\nContent-Type: {mime}\r\n\r\n")
                .as_bytes(),
        );
        body.extend_from_slice(&bytes);
        body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
        let res = self
            .client
            .post(format!("{UPLOAD}/files"))
            .bearer_auth(&self.token)
            .query(&[("uploadType", "multipart"), ("fields", "id")])
            .header(
                "Content-Type",
                format!("multipart/related; boundary={boundary}"),
            )
            .body(body)
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        let v: Value = check(res).await?.json().await.map_err(|_| SERVER)?;
        Ok(v["id"].as_str().ok_or(SERVER)?.to_string())
    }

    /// Moves a file to "Deleted media", at the top of the Drive, where it stays until abdallah
    /// deletes it there (29 Dec). A small copy the app made goes to the Drive's own trash: the
    /// file it was made from is kept. Whether it isn't in use any more: one already gone counts.
    pub async fn trash(&self, id: &str) -> bool {
        // Drive answers "too many" or stumbles now and then: asked again before giving up.
        for wait in [0, 400, 1500] {
            tokio::time::sleep(std::time::Duration::from_millis(wait)).await;
            match self.put_away(&urlencode(id)).await {
                Ok(()) => return true,
                Err(e) => eprintln!("drive delete: {}", e.code),
            }
        }
        false
    }

    async fn put_away(&self, id: &str) -> Result<(), Fail> {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Now {
            #[serde(default)]
            trashed: bool,
            #[serde(default)]
            parents: Vec<String>,
            #[serde(default)]
            app_properties: HashMap<String, String>,
        }
        let url = format!("{API}/files/{id}");
        let res = self
            .client
            .get(&url)
            .bearer_auth(&self.token)
            .query(&[("fields", "trashed,parents,appProperties")])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        if res.status().as_u16() == 404 {
            return Ok(());
        }
        let now: Now = check(res).await?.json().await.map_err(|_| SERVER)?;
        if now.trashed || now.app_properties.contains_key(DELETED) {
            return Ok(());
        }
        let change = self.client.patch(&url).bearer_auth(&self.token);
        let change = if now.app_properties.contains_key("copy_of") {
            change.json(&json!({ "trashed": true }))
        } else {
            let (year, month) = month_of(crate::photo::now());
            let section = section_of(now.app_properties.get("purpose").map(String::as_str));
            let to = self
                .deleted_folder(section, &format!("{year}-{month:02}"))
                .await?;
            change
                .query(&[
                    ("addParents", to.as_str()),
                    ("removeParents", now.parents.join(",").as_str()),
                ])
                .json(&json!({ "appProperties": deleted_marks(&now.app_properties) }))
        };
        let res = change.send().await.map_err(|_| UNREACHABLE)?;
        if res.status().as_u16() == 404 {
            return Ok(());
        }
        check(res).await.map(|_| ())
    }

    /// "Deleted media/Media/2026-12". Many files go at once: the lock makes one folder, not ten.
    async fn deleted_folder(&self, section: &str, month: &str) -> Result<String, Fail> {
        let mut known = self.deleted.lock().await;
        let key = format!("{section}/{month}");
        if let Some(id) = known.get(&key) {
            return Ok(id.clone());
        }
        let id = self.folder(&["Deleted media", section, month]).await?;
        known.insert(key, id.clone());
        Ok(id)
    }

    /// The files that carry all of these properties, not in the trash (at most 100).
    pub async fn marked(&self, props: &[(&str, &str)]) -> Result<Vec<String>, Fail> {
        let res = self
            .client
            .get(format!("{API}/files"))
            .bearer_auth(&self.token)
            .query(&[
                ("q", marked_query(props).as_str()),
                ("fields", "files(id)"),
                ("pageSize", "100"),
            ])
            .send()
            .await
            .map_err(|_| UNREACHABLE)?;
        let v: Value = check(res).await?.json().await.map_err(|_| SERVER)?;
        let ids = v["files"].as_array().into_iter().flatten();
        Ok(ids
            .filter_map(|f| f["id"].as_str().map(str::to_string))
            .collect())
    }

    /// An upload that couldn't be recorded doesn't stay on the Drive, nor its small copy.
    /// Only `person`'s own, and only when the app really has no record of it.
    pub async fn discard(&self, db: &crate::Service, person: &str, id: &str) {
        let id = urlencode(id);
        let Ok(file) = self.describe(&id).await else {
            return;
        };
        if file.prop("person") != Some(person) {
            return;
        }
        let known = db
            .json(db.request(
                reqwest::Method::GET,
                &format!("files?drive_id=eq.{id}&select=id"),
            ))
            .await;
        if !known.is_ok_and(|k| k.as_array().is_some_and(Vec::is_empty)) {
            return;
        }
        for copy in self.marked(&[("copy_of", &id)]).await.unwrap_or_default() {
            self.trash(&copy).await;
        }
        self.trash(&id).await;
    }
}

/// What a file in "Deleted media" carries, in place of all it had.
const DELETED: &str = "deleted";

/// A deleted file loses its marks: a search for somebody's photos, or for a question's
/// pictures, must never find it again.
fn deleted_marks(had: &HashMap<String, String>) -> Value {
    let mut marks: serde_json::Map<String, Value> =
        had.keys().map(|k| (k.clone(), Value::Null)).collect();
    marks.insert(DELETED.into(), "yes".into());
    marks.into()
}

/// The folder a deleted file goes to, by what it was sent for: the app's own section names.
fn section_of(purpose: Option<&str>) -> &'static str {
    match purpose {
        Some("media") => "Media",
        Some("profile_photo") => "Members",
        Some(
            "session_file" | "question_picture" | "application_file" | "workshop_artwork"
            | "workshop_task_file",
        ) => "Workshops",
        Some("project_task_file") => "Projects",
        Some("achievement_file") => "Achievements",
        Some("news_file") => "News",
        Some("item_photo") => "Logistics",
        Some("contact_file") => "Contacts",
        Some("paper_scan") => "Secretary",
        Some("task_file") => "Tickets",
        Some("certificate" | "check_page_file") => "Certificates",
        Some("badge_mark") => "Badges",
        Some("recap_back") => "Year recaps",
        Some("email_file") => "Emails",
        Some("font") => "Fonts",
        _ => "Other",
    }
}

/// The year and the month of a moment, in seconds since 1970. In Algeria, an hour ahead of
/// UTC all year.
fn month_of(seconds: u64) -> (u64, u64) {
    let days = (seconds + 3600) / 86_400 + 719_468;
    let of_era = days % 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let day = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let year = year + days / 146_097 * 400;
    if month < 10 {
        (year, month + 3)
    } else {
        (year + 1, month - 9)
    }
}

/// Drive's search for files carrying these properties. The values are ids and purposes:
/// anything else in them is left out, so none can change the search.
fn marked_query(props: &[(&str, &str)]) -> String {
    let mut q = String::from("trashed = false");
    for (key, value) in props {
        let value: String = value
            .chars()
            .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
            .collect();
        q += &format!(" and appProperties has {{ key='{key}' and value='{value}' }}");
    }
    q
}

fn urlencode(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect()
}

/// A picture, turned upright from its camera orientation.
fn upright(bytes: &[u8]) -> Result<image::DynamicImage, Fail> {
    use image::{DynamicImage, ImageDecoder, ImageReader};
    let mut decoder = ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| crate::WRONG_TYPE)?
        .into_decoder()
        .map_err(|_| crate::WRONG_TYPE)?;
    let orientation = decoder
        .orientation()
        .unwrap_or(image::metadata::Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).map_err(|_| crate::WRONG_TYPE)?;
    img.apply_orientation(orientation);
    Ok(img)
}

/// The square copy of a picture (256 px for a profile photo), as a JPEG.
pub fn square_jpeg(bytes: &[u8], side: u32) -> Result<Vec<u8>, Fail> {
    let small = upright(bytes)?.resize_to_fill(side, side, image::imageops::FilterType::Lanczos3);
    jpeg(&small)
}

/// The whole picture, its longest side at most `side`, as a JPEG.
pub fn small_jpeg(bytes: &[u8], side: u32) -> Result<Vec<u8>, Fail> {
    let img = upright(bytes)?;
    if img.width().max(img.height()) <= side {
        return jpeg(&img);
    }
    jpeg(&img.resize(side, side, image::imageops::FilterType::Lanczos3))
}

fn jpeg(img: &image::DynamicImage) -> Result<Vec<u8>, Fail> {
    // What is see-through stands on white: a drawing's black lines would vanish on black.
    let small = if img.color().has_alpha() {
        let mut page = image::RgbaImage::from_pixel(
            img.width(),
            img.height(),
            image::Rgba([255, 255, 255, 255]),
        );
        image::imageops::overlay(&mut page, &img.to_rgba8(), 0, 0);
        image::DynamicImage::from(page).to_rgb8()
    } else {
        img.to_rgb8()
    };
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85)
        .encode_image(&small)
        .map_err(|_| SERVER)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_copy_keeps_its_shape() {
        let img = image::RgbImage::from_pixel(1200, 800, image::Rgb([120, 90, 60]));
        let mut png = Vec::new();
        image::DynamicImage::from(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let out = image::load_from_memory(&small_jpeg(&png, 640).unwrap()).unwrap();
        assert_eq!((out.width(), out.height()), (640, 427));
        assert!(small_jpeg(b"not a picture", 640).is_err());
    }

    #[test]
    fn a_see_through_drawing_stands_on_white() {
        let img = image::RgbaImage::from_pixel(40, 40, image::Rgba([0, 0, 0, 0]));
        for f in [
            image::ImageFormat::Png,
            image::ImageFormat::Gif,
            image::ImageFormat::WebP,
        ] {
            let mut sent = std::io::Cursor::new(Vec::new());
            image::DynamicImage::from(img.clone())
                .write_to(&mut sent, f)
                .unwrap();
            let copy = small_jpeg(sent.get_ref(), 640).unwrap();
            let copy = image::load_from_memory(&copy).unwrap().to_rgb8();
            assert!(copy.get_pixel(20, 20).0.iter().all(|c| *c > 250), "{f:?}");
        }
    }

    #[test]
    fn makes_a_square_jpeg() {
        let img = image::RgbImage::from_pixel(400, 300, image::Rgb([120, 90, 60]));
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let out = square_jpeg(&png, 256).unwrap();
        let back = image::load_from_memory(&out).unwrap();
        assert_eq!((back.width(), back.height()), (256, 256));
    }

    #[test]
    fn not_a_picture_is_refused() {
        assert!(square_jpeg(b"not a picture", 256).is_err());
    }

    #[test]
    fn a_search_cannot_be_changed_by_a_value() {
        assert_eq!(
            marked_query(&[("person", "a-1"), ("purpose", "x' or name != '")]),
            "trashed = false and appProperties has { key='person' and value='a-1' } \
             and appProperties has { key='purpose' and value='xorname' }"
        );
    }

    #[test]
    fn a_deleted_file_is_filed_by_month() {
        assert_eq!(month_of(0), (1970, 1));
        assert_eq!(month_of(1_709_161_200), (2024, 2)); // 28 Feb 2024, 23:00 UTC
        assert_eq!(month_of(1_709_247_599), (2024, 2)); // 29 Feb, last second in Algeria
        assert_eq!(month_of(1_709_247_600), (2024, 3));
        assert_eq!(month_of(1_798_757_999), (2026, 12));
        assert_eq!(month_of(1_798_758_000), (2027, 1)); // midnight in Algeria
    }

    #[test]
    fn a_deleted_file_loses_its_marks() {
        let had = [("person", "a-1"), ("purpose", "profile_photo")]
            .map(|(k, v)| (k.to_string(), v.to_string()));
        assert_eq!(
            deleted_marks(&had.into()),
            json!({ "person": null, "purpose": null, "deleted": "yes" })
        );
    }

    /// A new kind of file gets its folder in "Deleted media" when it is added.
    #[test]
    fn every_kind_of_file_has_its_folder() {
        let here = env!("CARGO_MANIFEST_DIR");
        let mut kinds = 0;
        for dir in ["src", "api"] {
            for f in std::fs::read_dir(format!("{here}/{dir}")).unwrap() {
                let f = f.unwrap().path();
                if f.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                let code = std::fs::read_to_string(&f).unwrap();
                for kind in code.split("PURPOSE: &str = \"").skip(1) {
                    let kind = kind.split('"').next().unwrap();
                    if f.ends_with("drive.rs") {
                        continue;
                    }
                    kinds += 1;
                    assert_ne!(section_of(Some(kind)), "Other", "{kind}");
                }
            }
        }
        assert!(kinds >= 19, "{kinds}");
    }

    #[test]
    fn ids_keep_only_safe_characters() {
        assert_eq!(urlencode("1aB-_x/../?"), "1aB-_x");
    }
}
