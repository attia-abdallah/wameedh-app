//! Emails from the club's Gmail over SMTP (decided 10 Dec: Gmail SMTP, free). The
//! address and its app password live only in Vercel's environment as `SMTP_USER` and
//! `SMTP_PASSWORD`, pasted there by abdallah; without them nothing is sent.

use lettre::message::{Mailbox, header::ContentType};
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

/// The P0.21 copy: what was removed and what stays, in the person's language.
pub fn deleted_text(lang: &str) -> (&'static str, &'static str) {
    match lang {
        "ar" => (
            "حُذف حسابك في وميض",
            "حُذف حسابك في وميض. حُذف ملفك وترشحاتك وتسليماتك. تبقى الشهادات المؤكدة صالحة في صفحة التحقق. يمكنك إنشاء حساب جديد في أي وقت.\n\nأسئلة؟ wameedh.sc@gmail.com",
        ),
        "fr" => (
            "Ton compte Wameedh est supprimé",
            "Ton compte Wameedh est supprimé. Ton profil, tes candidatures et tes rendus sont supprimés. Les certificats confirmés restent valables sur la page de vérification. Tu peux créer un nouveau compte à tout moment.\n\nDes questions ? wameedh.sc@gmail.com",
        ),
        _ => (
            "Your Wameedh account is deleted",
            "Your Wameedh account is deleted. Your profile, applications and hand-ins are removed. Confirmed certificates keep working on the verify page. You can create a new account at any time.\n\nQuestions? wameedh.sc@gmail.com",
        ),
    }
}

/// Sends the P0.21 copy; false when Gmail isn't set up or the send failed.
pub async fn send_deleted(to: &str, lang: &str) -> bool {
    let (subject, body) = deleted_text(lang);
    send(to, subject, body).await
}

async fn send(to: &str, subject: &str, body: &str) -> bool {
    let (Ok(user), Ok(pass)) = (std::env::var("SMTP_USER"), std::env::var("SMTP_PASSWORD")) else {
        return false;
    };
    let (Ok(from), Ok(to)) = (
        format!("Wameedh <{user}>").parse::<Mailbox>(),
        to.parse::<Mailbox>(),
    ) else {
        return false;
    };
    let Ok(message) = Message::builder()
        .from(from)
        .to(to)
        .subject(subject)
        .header(ContentType::TEXT_PLAIN)
        .body(body.to_string())
    else {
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
