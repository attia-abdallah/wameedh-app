//! Emails from the club's Gmail over SMTP (decided 10 Dec: Gmail SMTP, free). The
//! address and its app password live only in Vercel's environment as `SMTP_USER` and
//! `SMTP_PASSWORD`, pasted there by abdallah; without them nothing is sent.

use lettre::message::{Attachment, Mailbox, MultiPart, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// The P0.21 copy: what was removed and what stays, in the person's language.
pub fn deleted_text(lang: &str) -> (&'static str, &'static str) {
    match lang {
        "ar" => (
            "حُذف حسابك في وميض",
            "حُذف حسابك في وميض. لا يمكن تسجيل الدخول به بعد الآن، ولا يظهر ملفك لبقية الأعضاء. يبقى لدى النادي ما قمت به وما رفعته، وتبقى الشهادات المؤكدة صالحة في صفحة التحقق. يمكنك إنشاء حساب جديد في أي وقت.\n\nأسئلة؟ wameedh.sc@gmail.com",
        ),
        "fr" => (
            "Ton compte Wameedh est supprimé",
            "Ton compte Wameedh est supprimé. On ne peut plus s’y connecter et ton profil n’apparaît plus aux autres membres. Ce que tu as fait et envoyé reste au club, et les certificats confirmés restent valables sur la page de vérification. Tu peux créer un nouveau compte à tout moment.\n\nDes questions ? wameedh.sc@gmail.com",
        ),
        _ => (
            "Your Wameedh account is deleted",
            "Your Wameedh account is deleted. Nobody can log in to it, and other members no longer see your profile. What you did and uploaded stays with the club, and confirmed certificates keep working on the verify page. You can create a new account at any time.\n\nQuestions? wameedh.sc@gmail.com",
        ),
    }
}

/// Sends the P0.21 copy; false when Gmail isn't set up or the send failed.
pub async fn send_deleted(to: &str, lang: &str) -> bool {
    let (subject, body) = deleted_text(lang);
    send(to, subject, body, None, None).await
}

/// The P0.21 code email (abdallah, 12 Dec): its heading in the error colour says the
/// account is about to be deleted, then what goes and what stays, the code, and what
/// to do if it wasn't them. (subject, heading, body before the code, body after it).
pub fn delete_code_text(lang: &str) -> [&'static str; 4] {
    match lang {
        "ar" => [
            "رمز حذف حسابك في وميض",
            "طلبتَ حذف حسابك في وميض",
            "إذا أدخلت هذا الرمز، يُحذف حسابك نهائيًا: لا يمكن تسجيل الدخول به، ولا يظهر ملفك لبقية الأعضاء. يبقى لدى النادي ما قمت به وما رفعته، وتبقى الشهادات المؤكدة صالحة في صفحة التحقق. الرمز:",
            "يعمل لمدة 10 دقائق. إذا لم تكن أنت، غيّر كلمة المرور الآن ولا تعطِ هذا الرمز لأحد.",
        ],
        "fr" => [
            "Code pour supprimer ton compte Wameedh",
            "Tu as demandé à supprimer ton compte Wameedh",
            "Si tu saisis ce code, ton compte est supprimé pour de bon : on ne peut plus s’y connecter et ton profil n’apparaît plus aux autres membres. Ce que tu as fait et envoyé reste au club, et les certificats confirmés restent valables sur la page de vérification. Le code :",
            "Il marche 10 minutes. Si ce n’était pas toi, change ton mot de passe maintenant et ne donne ce code à personne.",
        ],
        _ => [
            "Code to delete your Wameedh account",
            "You asked to delete your Wameedh account",
            "If you enter this code, your account is deleted for good: nobody can log in to it, and other members no longer see your profile. What you did and uploaded stays with the club, and confirmed certificates keep working on the verify page. The code:",
            "It works for 10 minutes. If this wasn’t you, change your password now and don’t give this code to anyone.",
        ],
    }
}

/// Sends the P0.21 code; false when Gmail isn't set up or the send failed.
pub async fn send_delete_code(to: &str, lang: &str, code: &str) -> bool {
    let [subject, heading, before, after] = delete_code_text(lang);
    let text = format!("{heading}\n\n{before}\n\n{code}\n\n{after}\n\nwameedh.sc@gmail.com");
    let dir = if lang == "ar" { "rtl" } else { "ltr" };
    // Frostlight (day) error, ink and muted: emails open on light backgrounds.
    let html = format!(
        "<div dir=\"{dir}\" style=\"font-family:'IBM Plex Sans',Arial,sans-serif;color:#0B1422;max-width:520px\">\
         <h1 style=\"color:#A83630;font-size:22px;font-weight:600;margin:0 0 16px\">{heading}</h1>\
         <p style=\"font-size:16px;line-height:24px;margin:0 0 16px\">{before}</p>\
         <p dir=\"ltr\" style=\"font-family:'IBM Plex Mono',monospace;font-size:28px;letter-spacing:6px;margin:0 0 16px\">{code}</p>\
         <p style=\"font-size:16px;line-height:24px;margin:0 0 16px\">{after}</p>\
         <p style=\"font-size:14px;color:#566578;margin:0\">wameedh.sc@gmail.com</p></div>"
    );
    send(to, subject, &text, Some(&html), None).await
}

/// A P0.46 notification, already drawn (server/src/notify.rs); false when Gmail isn't
/// set up or the send failed.
pub async fn send_note(to: &str, subject: &str, text: &str, html: &str) -> bool {
    send(to, subject, text, Some(html), None).await
}

/// A file that goes with an email.
pub struct Attached {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

/// The same, with a file.
pub async fn send_with(
    to: &str,
    subject: &str,
    text: &str,
    html: &str,
    file: Option<&Attached>,
) -> bool {
    send(to, subject, text, Some(html), file).await
}

/// The words, as text and as a page, and the file after them when there is one.
fn parts(text: &str, html: &str, file: Option<&Attached>) -> MultiPart {
    let words = MultiPart::alternative_plain_html(text.to_string(), html.to_string());
    let Some(f) = file else {
        return words;
    };
    let kind = ContentType::parse(&f.mime)
        .or_else(|_| ContentType::parse("application/octet-stream"))
        .unwrap_or(ContentType::TEXT_PLAIN);
    MultiPart::mixed()
        .multipart(words)
        .singlepart(Attachment::new(f.name.clone()).body(f.bytes.clone(), kind))
}

async fn send(
    to: &str,
    subject: &str,
    body: &str,
    html: Option<&str>,
    file: Option<&Attached>,
) -> bool {
    let (Ok(user), Ok(pass)) = (std::env::var("SMTP_USER"), std::env::var("SMTP_PASSWORD")) else {
        return false;
    };
    let (Ok(from), Ok(to)) = (
        format!("Wameedh <{user}>").parse::<Mailbox>(),
        to.parse::<Mailbox>(),
    ) else {
        return false;
    };
    let builder = Message::builder().from(from).to(to).subject(subject);
    let built = match html {
        Some(h) => builder.multipart(parts(body, h, file)),
        None => builder
            .header(ContentType::TEXT_PLAIN)
            .body(body.to_string()),
    };
    let Ok(message) = built else {
        return false;
    };
    let Ok(transport) = AsyncSmtpTransport::<Tokio1Executor>::relay("smtp.gmail.com") else {
        return false;
    };
    transport
        .credentials(Credentials::new(user, pass))
        .build()
        .send(message)
        .await
        .is_ok()
}

#[cfg(test)]
mod attached_tests {
    use super::*;

    #[test]
    fn a_file_goes_after_the_words() {
        let file = Attached {
            name: "Plan.pdf".into(),
            mime: "application/pdf".into(),
            bytes: b"%PDF-1.7".to_vec(),
        };
        let with =
            String::from_utf8_lossy(&parts("Hello", "<p>Hello</p>", Some(&file)).formatted())
                .into_owned();
        assert!(with.contains("multipart/mixed"));
        assert!(with.contains("Plan.pdf"));
        assert!(with.contains("application/pdf"));
        let without =
            String::from_utf8_lossy(&parts("Hello", "<p>Hello</p>", None).formatted()).into_owned();
        assert!(!without.contains("mixed"));
    }
}
