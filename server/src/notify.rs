//! P0.46 Send a notification, "Also by email": the app sends the note into the Inbox
//! itself (public.send_notification), then asks here for the emails of that batch. The
//! database hands each batch's emails out once, only to the person who sent it, within
//! 15 minutes; the text arrives as pieces (bold, italic, underline, links), drawn here
//! with everything escaped, so nothing a sender typed becomes markup.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use futures_util::future::join_all;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::mail::Attached;
use crate::{Fail, SERVER, Service, mail};

/// Gmail didn't take every email (or isn't set up): the notes are in the Inbox anyway.
pub const NOT_SENT: Fail = Fail::new(502, "N-500");

#[derive(Deserialize)]
pub struct Ask {
    #[serde(default)]
    pub batch: String,
    /// Not a batch: the next few emails this person's sending left in the queue (P2.19).
    #[serde(default)]
    pub queued: bool,
    /// en, fr or ar: the language of the email's own words (the sender's).
    #[serde(default)]
    pub lang: String,
}

#[derive(Deserialize, Default)]
pub struct Piece {
    #[serde(default)]
    pub t: String,
    #[serde(default)]
    pub b: bool,
    #[serde(default)]
    pub i: bool,
    #[serde(default)]
    pub u: bool,
    #[serde(default)]
    pub href: Option<String>,
}

pub fn escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// The pieces as HTML (escaped, line breaks kept) and as plain text.
pub fn draw(pieces: &[Piece]) -> (String, String) {
    let mut html = String::new();
    let mut text = String::new();
    for p in pieces {
        let mut h = escape(&p.t).replace('\n', "<br>");
        if p.b {
            h = format!("<b>{h}</b>");
        }
        if p.i {
            h = format!("<i>{h}</i>");
        }
        if p.u {
            h = format!("<u>{h}</u>");
        }
        match p.href.as_deref().filter(|u| {
            u.starts_with("https://") || u.starts_with("http://") || u.starts_with("mailto:")
        }) {
            Some(url) => {
                html.push_str(&format!(
                    "<a href=\"{}\" style=\"color:#2F5F9E\">{h}</a>",
                    escape(url)
                ));
                text.push_str(&format!("{} ({url})", p.t));
            }
            None => {
                html.push_str(&h);
                text.push_str(&p.t);
            }
        }
    }
    (html, text)
}

/// "Warning, from Nour Hamidi" in the sender's language.
pub fn from_line(lang: &str, warning: bool, name: &str) -> String {
    match (lang, warning) {
        ("ar", true) => format!("تنبيه، من {name}"),
        ("ar", false) => format!("ملاحظة، من {name}"),
        ("fr", true) => format!("Avertissement, de {name}"),
        ("fr", false) => format!("Note, de {name}"),
        (_, true) => format!("Warning, from {name}"),
        (_, false) => format!("Note, from {name}"),
    }
}

/// Emails the batch; the number sent. N-500 when one or more didn't go.
pub async fn email(db: &Service, sender: &str, ask: &Ask) -> Result<Value, Fail> {
    let rows = db
        .json(
            db.request(reqwest::Method::POST, "rpc/notify_emails")
                .json(&json!({ "batch": ask.batch, "sender": sender })),
        )
        .await?;
    let rows = rows.as_array().ok_or(SERVER)?;
    let dir = if ask.lang == "ar" { "rtl" } else { "ltr" };
    let mut sent = 0;
    for r in rows {
        let to = r["email"].as_str().unwrap_or_default();
        let title = r["title"].as_str().unwrap_or_default();
        let warning = r["tone"] == "warning";
        let from = from_line(
            &ask.lang,
            warning,
            r["from_name"].as_str().unwrap_or("Wameedh"),
        );
        let pieces: Vec<Piece> = serde_json::from_value(r["body"].clone()).unwrap_or_default();
        let (body_html, body_text) = draw(&pieces);
        let text = format!("{from}\n\n{title}\n\n{body_text}\n\nwameedh.sc@gmail.com");
        // Frostlight (day) colours: emails open on light backgrounds; a warning's line
        // in the error colour, as the Inbox shows it.
        let line_colour = if warning { "#A83630" } else { "#566578" };
        let html = format!(
            "<div dir=\"{dir}\" style=\"font-family:'IBM Plex Sans',Arial,sans-serif;color:#0B1422;max-width:520px\">\
             <p style=\"font-size:14px;color:{line_colour};margin:0 0 12px\">{}</p>\
             <h1 style=\"font-size:22px;font-weight:600;margin:0 0 16px\">{}</h1>\
             <p style=\"font-size:16px;line-height:24px;margin:0 0 16px\">{body_html}</p>\
             <p style=\"font-size:14px;color:#566578;margin:0\">wameedh.sc@gmail.com</p></div>",
            escape(&from),
            escape(title)
        );
        if mail::send_note(to, title, &text, &html).await {
            sent += 1;
        }
    }
    if sent < rows.len() {
        return Err(NOT_SENT);
    }
    Ok(json!({ "emailed": sent }))
}

/// An email from the queue: its text as typed, escaped, in its own direction.
pub fn draw_queued(body: &str, lang: &str) -> String {
    let (dir, side) = if lang == "ar" {
        ("rtl", "right")
    } else {
        ("ltr", "left")
    };
    let words = escape(body).replace('\n', "<br>");
    format!(
        "<div dir=\"{dir}\" style=\"font-family:'IBM Plex Sans',Arial,sans-serif;color:#0B1422;max-width:520px;text-align:{side}\">\
         <p style=\"font-size:16px;line-height:24px;margin:0 0 16px\">{words}</p>\
         <p style=\"font-size:14px;color:#566578;margin:0\">wameedh.sc@gmail.com</p></div>"
    )
}

/// The files these emails carry, each read once from the Drive.
async fn files_of(client: &reqwest::Client, rows: &[Value]) -> HashMap<String, Attached> {
    let mut files = HashMap::new();
    for f in rows.iter().map(|r| &r["file"]) {
        let Some(id) = f["drive_id"].as_str().filter(|id| !files.contains_key(*id)) else {
            continue;
        };
        let Ok(drive) = Drive::connect(client).await else {
            break;
        };
        if let Ok(bytes) = drive.download(id).await {
            files.insert(
                id.to_string(),
                Attached {
                    name: f["name"].as_str().unwrap_or("File").to_string(),
                    mime: f["mime"].as_str().unwrap_or_default().to_string(),
                    bytes,
                },
            );
        }
    }
    files
}

/// Sends the next few emails of the queue, side by side: one person's, or everyone's
/// (the morning's call). The database hands each out once and keeps to Gmail's day.
/// Answers how many it took; none means nothing is left for now.
pub async fn send_queued(
    client: &reqwest::Client,
    db: &Service,
    sender: Option<&str>,
) -> Result<Value, Fail> {
    let rows = db
        .json(
            db.request(reqwest::Method::POST, "rpc/take_emails")
                .json(&json!({ "sender": sender, "how_many": 5 })),
        )
        .await?;
    let rows = rows.as_array().ok_or(SERVER)?;
    let files = &files_of(client, rows).await;
    let each = rows.iter().map(|r| async move {
        let (body, lang) = (
            r["body"].as_str().unwrap_or_default(),
            r["lang"].as_str().unwrap_or("en"),
        );
        let asked = r["file"]["drive_id"].as_str();
        let file = asked.and_then(|id| files.get(id));
        // Never without the file its writer attached: it can be sent again.
        let ok = (asked.is_none() || file.is_some())
            && mail::send_with(
                r["email"].as_str().unwrap_or_default(),
                r["subject"].as_str().unwrap_or_default(),
                &format!("{body}\n\nwameedh.sc@gmail.com"),
                &draw_queued(body, lang),
                file,
            )
            .await;
        db.json(
            db.request(reqwest::Method::POST, "rpc/email_done")
                .json(&json!({ "email": r["id"], "ok": ok })),
        )
        .await?;
        Ok::<bool, Fail>(ok)
    });
    let mut sent = 0;
    for went in join_all(each).await {
        sent += usize::from(went?);
    }
    Ok(json!({ "taken": rows.len(), "sent": sent }))
}

/// 08:00: what Gmail's day left over. Stops before the function's own time runs out;
/// whatever still waits is due and goes with the next call.
pub async fn send_due(client: &reqwest::Client, db: &Service) -> Result<Value, Fail> {
    let start = Instant::now();
    let mut all = 0;
    while start.elapsed() < Duration::from_secs(40) {
        let v = send_queued(client, db, None).await?;
        if v["taken"] == 0 {
            break;
        }
        all += v["sent"].as_u64().unwrap_or(0);
    }
    Ok(json!({ "sent": all }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_queued_email_is_escaped() {
        let html = draw_queued("Hello <b>\nthere", "ar");
        assert!(html.contains("Hello &lt;b&gt;<br>there"));
        assert!(html.contains("dir=\"rtl\""));
    }

    #[test]
    fn draws_pieces_escaped() {
        let pieces = vec![
            Piece {
                t: "<script>x</script> ".into(),
                ..Default::default()
            },
            Piece {
                t: "One more".into(),
                b: true,
                ..Default::default()
            },
            Piece {
                t: "site".into(),
                href: Some("javascript:alert(1)".into()),
                ..Default::default()
            },
            Piece {
                t: "club".into(),
                href: Some("https://wameedh.tech".into()),
                ..Default::default()
            },
        ];
        let (html, text) = draw(&pieces);
        assert!(html.starts_with("&lt;script&gt;x&lt;/script&gt; <b>One more</b>site"));
        assert!(
            html.ends_with("<a href=\"https://wameedh.tech\" style=\"color:#2F5F9E\">club</a>")
        );
        assert!(!html.contains("javascript"));
        assert!(text.ends_with("club (https://wameedh.tech)"));
    }
}
