//! P2.15 Notifications: what lands in Inbox also reaches the person's phones (Firebase
//! Cloud Messaging) and browsers (Web Push). The database keeps the queue
//! (public.push_due, public.push_done); this empties it. A note says the same here as in
//! Inbox, in each device's own language (server/words).
//!
//! A browser only takes a note encrypted for it (RFC 8291) and signed by us (VAPID, RFC
//! 8292). Our key comes from the service key, as the photo links' does, so there is no
//! secret more to keep; GET /api/push gives its public half. A phone needs Firebase's
//! service account, pasted by abdallah in FIREBASE_SERVICE_ACCOUNT.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use futures_util::future::join_all;
use p256::ecdsa::signature::Signer;
use p256::elliptic_curve::sec1::ToEncodedPoint;
use ring::rand::{SecureRandom, SystemRandom};
use ring::{aead, hkdf, hmac};
use serde::Deserialize;
use serde_json::{Value, json};
use wameedh_words::Lang;
use wameedh_words::note::{Note, Opens, answers, plain, said, short};

use crate::{Fail, SERVER, Service, env};

/// A note is worth showing for a day; after that it waits in Inbox.
const KEEP: u32 = 86_400;
/// One round's notes, and for how long a call goes on asking for more.
const ROUND: u32 = 100;
const AT_MOST: Duration = Duration::from_secs(20);
const CLUB: &str = "mailto:wameedh.sc@gmail.com";

#[derive(Debug, Deserialize)]
struct Due {
    note: String,
    kind: String,
    #[serde(default)]
    data: Value,
    #[serde(default)]
    devices: Vec<Device>,
}

#[derive(Debug, Clone, Deserialize)]
struct Device {
    id: String,
    kind: String,
    address: String,
    keys: Option<Keys>,
    #[serde(default)]
    lang: Lang,
}

#[derive(Debug, Clone, Deserialize)]
struct Keys {
    p256dh: String,
    auth: String,
}

/// What became of one note on one device.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Outcome {
    Sent,
    /// The device doesn't exist any more, or never could take one.
    Gone,
    /// This note will never go to it; the device stays.
    Refused,
    /// Worth another try in a few minutes.
    Later,
}

fn outcome(status: u16) -> Outcome {
    match status {
        200..=299 => Outcome::Sent,
        // 403: signed with a key that isn't ours any more; the app registers it again.
        403 | 404 | 410 => Outcome::Gone,
        408 | 429 | 500.. => Outcome::Later,
        _ => Outcome::Refused,
    }
}

/// What the device shows, and which note opens.
fn shown(n: &Due, lang: Lang) -> Value {
    let note = Note {
        id: n.note.clone(),
        kind: n.kind.clone(),
        data: n.data.clone(),
        ..Note::default()
    };
    let s = said(lang, &note);
    let mut v = json!({
        "note": n.note,
        "kind": n.kind,
        "title": short(&s.title, 200),
        "body": short(&plain(&s.body), 400),
        "lang": lang.tag(),
    });
    // A reminder is answered from its buttons (P2.11).
    if let (Some(Opens::Answer { session, .. }), Value::Object(m)) = (s.opens, &mut v) {
        let [yes, no] = answers(lang);
        for (key, says) in [("session", session), ("yes", yes), ("no", no)] {
            m.insert(key.into(), says.into());
        }
    }
    v
}

/// Empties the queue; how many notes left it. Whoever calls, only what is due goes.
pub async fn send_due(client: &reqwest::Client, db: &Service) -> Result<Value, Fail> {
    let start = Instant::now();
    let vapid = Vapid::own()?;
    // Asked for once, and only when a phone waits.
    let mut firebase: Option<Option<Firebase>> = None;
    let mut done = 0;
    while start.elapsed() < AT_MOST {
        let due = db
            .json(
                db.request(reqwest::Method::POST, "rpc/push_due")
                    .json(&json!({ "most": ROUND })),
            )
            .await?;
        let due: Vec<Due> = serde_json::from_value(due).map_err(|_| SERVER)?;
        if due.is_empty() {
            break;
        }
        if firebase.is_none()
            && due
                .iter()
                .flat_map(|n| &n.devices)
                .any(|d| d.kind == "android")
        {
            firebase = Some(Firebase::connect(client).await);
        }
        let phones = firebase.as_ref().and_then(Option::as_ref);
        let all = join_all(due.iter().flat_map(|n| {
            let vapid = &vapid;
            n.devices.iter().map(move |d| async move {
                let what = shown(n, d.lang);
                let o = match d.kind.as_str() {
                    "web" => vapid.send(client, d, &what).await,
                    _ => match phones {
                        Some(f) => f.send(client, d, &what).await,
                        None => Outcome::Later,
                    },
                };
                (n.note.as_str(), d.id.as_str(), o)
            })
        }))
        .await;
        let sent: Vec<&str> = due
            .iter()
            .map(|n| n.note.as_str())
            .filter(|n| !all.iter().any(|(x, _, o)| x == n && *o == Outcome::Later))
            .collect();
        let gone: Vec<&str> = all
            .iter()
            .filter(|(_, _, o)| *o == Outcome::Gone)
            .map(|(_, d, _)| *d)
            .collect();
        done += sent.len();
        db.json(
            db.request(reqwest::Method::POST, "rpc/push_done")
                .json(&json!({ "sent": sent, "gone": gone })),
        )
        .await?;
        if due.len() < ROUND as usize {
            break;
        }
    }
    Ok(json!({ "sent": done }))
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// Header and claims, ready to be signed.
fn unsigned(alg: &str, claims: &Value) -> String {
    format!(
        "{}.{}",
        URL_SAFE_NO_PAD.encode(json!({ "typ": "JWT", "alg": alg }).to_string()),
        URL_SAFE_NO_PAD.encode(claims.to_string())
    )
}

// ---- Browsers

/// The browsers' own push services. An address elsewhere is nobody's browser, and the
/// server calls no other.
fn push_service(address: &str) -> Option<String> {
    let url = reqwest::Url::parse(address).ok()?;
    let host = url.host_str()?;
    let known = host == "fcm.googleapis.com"
        || host == "web.push.apple.com"
        || [
            ".push.services.mozilla.com",
            ".notify.windows.com",
            ".push.apple.com",
        ]
        .iter()
        .any(|end| host.ends_with(end));
    (known && url.scheme() == "https" && url.port().is_none() && url.username().is_empty())
        .then(|| format!("https://{host}"))
}

pub struct Vapid {
    key: p256::SecretKey,
}

impl Vapid {
    pub fn own() -> Result<Self, Fail> {
        Self::from_secret(&env("SUPABASE_SERVICE_KEY")?)
    }

    fn from_secret(secret: &str) -> Result<Self, Fail> {
        let base = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
        let own = hmac::sign(&base, b"wameedh web push");
        let key = p256::SecretKey::from_slice(own.as_ref()).map_err(|_| SERVER)?;
        Ok(Self { key })
    }

    /// What a browser is asked to trust when it subscribes.
    pub fn public(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.key.public_key().to_encoded_point(false).as_bytes())
    }

    fn authorization(&self, service: &str, at: u64) -> String {
        let claims = json!({ "aud": service, "exp": at + 12 * 3600, "sub": CLUB });
        let text = unsigned("ES256", &claims);
        let signed: p256::ecdsa::Signature =
            p256::ecdsa::SigningKey::from(&self.key).sign(text.as_bytes());
        format!(
            "vapid t={text}.{}, k={}",
            URL_SAFE_NO_PAD.encode(signed.to_bytes()),
            self.public()
        )
    }

    async fn send(&self, client: &reqwest::Client, d: &Device, what: &Value) -> Outcome {
        let (Some(service), Some(keys)) = (push_service(&d.address), &d.keys) else {
            return Outcome::Gone;
        };
        let mut salt = [0; 16];
        let mut own = [0; 32];
        let random = SystemRandom::new();
        if random.fill(&mut salt).is_err() || random.fill(&mut own).is_err() {
            return Outcome::Later;
        }
        let Ok(own) = p256::SecretKey::from_slice(&own) else {
            return Outcome::Later;
        };
        let Some(body) = sealed(keys, &own, salt, what.to_string().as_bytes()) else {
            return Outcome::Gone;
        };
        let res = client
            .post(&d.address)
            .header("authorization", self.authorization(&service, now()))
            .header("content-encoding", "aes128gcm")
            .header("content-type", "application/octet-stream")
            .header("ttl", KEEP.to_string())
            .header("urgency", "high")
            .timeout(Duration::from_secs(10))
            .body(body)
            .send()
            .await;
        match res {
            Ok(r) => outcome(r.status().as_u16()),
            Err(_) => Outcome::Later,
        }
    }
}

struct Long(usize);
impl hkdf::KeyType for Long {
    fn len(&self) -> usize {
        self.0
    }
}

fn derived<const N: usize>(salt: &[u8], secret: &[u8], info: &[&[u8]]) -> Option<[u8; N]> {
    let mut out = [0; N];
    hkdf::Salt::new(hkdf::HKDF_SHA256, salt)
        .extract(secret)
        .expand(info, Long(N))
        .ok()?
        .fill(&mut out)
        .ok()?;
    Some(out)
}

/// The text only this browser can read (RFC 8291, one aes128gcm record of RFC 8188). None
/// when its keys aren't keys.
fn sealed(keys: &Keys, own: &p256::SecretKey, salt: [u8; 16], text: &[u8]) -> Option<Vec<u8>> {
    let theirs = URL_SAFE_NO_PAD
        .decode(keys.p256dh.trim_end_matches('='))
        .ok()?;
    let auth = URL_SAFE_NO_PAD
        .decode(keys.auth.trim_end_matches('='))
        .ok()?;
    let point = p256::PublicKey::from_sec1_bytes(&theirs).ok()?;
    let theirs = point.to_encoded_point(false);
    let ours = own.public_key().to_encoded_point(false);
    let secret = p256::ecdh::diffie_hellman(own.to_nonzero_scalar(), point.as_affine());
    let ikm: [u8; 32] = derived(
        &auth,
        secret.raw_secret_bytes(),
        &[b"WebPush: info\0", theirs.as_bytes(), ours.as_bytes()],
    )?;
    let key: [u8; 16] = derived(&salt, &ikm, &[b"Content-Encoding: aes128gcm\0"])?;
    let nonce: [u8; 12] = derived(&salt, &ikm, &[b"Content-Encoding: nonce\0"])?;

    // 2 marks the last record.
    let mut record = [text, &[2]].concat();
    aead::LessSafeKey::new(aead::UnboundKey::new(&aead::AES_128_GCM, &key).ok()?)
        .seal_in_place_append_tag(
            aead::Nonce::assume_unique_for_key(nonce),
            aead::Aad::empty(),
            &mut record,
        )
        .ok()?;
    let mut body = salt.to_vec();
    body.extend(4096_u32.to_be_bytes());
    body.push(ours.as_bytes().len() as u8);
    body.extend(ours.as_bytes());
    body.extend(record);
    Some(body)
}

// ---- Phones

struct Firebase {
    project: String,
    token: String,
}

#[derive(Deserialize)]
struct Account {
    project_id: String,
    client_email: String,
    private_key: String,
}

impl Account {
    /// The signed text Google changes for a token.
    fn assertion(&self, at: u64) -> Option<String> {
        let pem: String = self
            .private_key
            .lines()
            .filter(|l| !l.starts_with("-----"))
            .map(str::trim)
            .collect();
        let key = ring::signature::RsaKeyPair::from_pkcs8(&STANDARD.decode(pem).ok()?).ok()?;
        let text = unsigned(
            "RS256",
            &json!({
                "iss": self.client_email,
                "scope": "https://www.googleapis.com/auth/firebase.messaging",
                "aud": "https://oauth2.googleapis.com/token",
                "iat": at,
                "exp": at + 3600,
            }),
        );
        let mut signed = vec![0; key.public().modulus_len()];
        key.sign(
            &ring::signature::RSA_PKCS1_SHA256,
            &SystemRandom::new(),
            text.as_bytes(),
            &mut signed,
        )
        .ok()?;
        Some(format!("{text}.{}", URL_SAFE_NO_PAD.encode(signed)))
    }
}

impl Firebase {
    /// None while the service account isn't there, or Google refuses it: the notes wait.
    async fn connect(client: &reqwest::Client) -> Option<Self> {
        #[derive(Deserialize)]
        struct Token {
            access_token: String,
        }
        let Ok(account) = env("FIREBASE_SERVICE_ACCOUNT") else {
            eprintln!("push: FIREBASE_SERVICE_ACCOUNT isn't set");
            return None;
        };
        // Never printed: the error could quote the key.
        let Ok(account) = serde_json::from_str::<Account>(&account) else {
            eprintln!("push: FIREBASE_SERVICE_ACCOUNT isn't the service account's JSON");
            return None;
        };
        let res = client
            .post("https://oauth2.googleapis.com/token")
            .form(&[
                (
                    "grant_type",
                    "urn:ietf:params:oauth:grant-type:jwt-bearer".to_string(),
                ),
                ("assertion", account.assertion(now())?),
            ])
            .send()
            .await
            .ok()?;
        if !res.status().is_success() {
            eprintln!(
                "push: Google refused the service account ({})",
                res.status()
            );
            return None;
        }
        Some(Self {
            project: account.project_id,
            token: res.json::<Token>().await.ok()?.access_token,
        })
    }

    async fn send(&self, client: &reqwest::Client, d: &Device, what: &Value) -> Outcome {
        let res = client
            .post(format!(
                "https://fcm.googleapis.com/v1/projects/{}/messages:send",
                self.project
            ))
            .bearer_auth(&self.token)
            .timeout(Duration::from_secs(10))
            .json(&phone_message(&d.address, what))
            .send()
            .await;
        match res {
            // Here 401 and 403 are about our account, not about the phone.
            Ok(r) if matches!(r.status().as_u16(), 401 | 403) => Outcome::Later,
            Ok(r) => outcome(r.status().as_u16()),
            Err(_) => Outcome::Later,
        }
    }
}

/// Data only: the app's own code draws it, with its buttons.
fn phone_message(token: &str, what: &Value) -> Value {
    json!({ "message": {
        "token": token,
        "data": what,
        "android": { "priority": "HIGH", "ttl": format!("{KEEP}s") },
    }})
}

#[cfg(test)]
mod tests {
    use super::*;

    fn b64(s: &str) -> Vec<u8> {
        URL_SAFE_NO_PAD.decode(s).unwrap()
    }

    /// The example of RFC 8291, appendix A.
    #[test]
    fn a_browser_can_read_it() {
        let keys = Keys {
            p256dh: "BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4".into(),
            auth: "BTBZMqHH6r4Tts7J_aSIgg".into(),
        };
        let own = p256::SecretKey::from_slice(&b64("yfWPiYE-n46HLnH0KqZOF1fJJU3MYrct3AELtAQ-oRw"))
            .unwrap();
        let salt = b64("DGv6ra1nlYgDCS1FRnbzlw").try_into().unwrap();
        let body = sealed(
            &keys,
            &own,
            salt,
            b"When I grow up, I want to be a watermelon",
        )
        .unwrap();
        assert_eq!(
            URL_SAFE_NO_PAD.encode(body),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn bad_keys_are_no_browser() {
        let own = Vapid::from_secret("a").unwrap().key;
        let keys = |p: &str, a: &str| Keys {
            p256dh: p.into(),
            auth: a.into(),
        };
        assert!(sealed(&keys("", ""), &own, [0; 16], b"x").is_none());
        assert!(sealed(&keys("AAAA", "BTBZMqHH6r4Tts7J_aSIgg"), &own, [0; 16], b"x").is_none());
    }

    #[test]
    fn the_key_stays_the_same_and_signs() {
        use p256::ecdsa::signature::Verifier;
        let v = Vapid::from_secret("sb_secret_example").unwrap();
        assert_eq!(
            v.public(),
            Vapid::from_secret("sb_secret_example").unwrap().public()
        );
        assert_ne!(v.public(), Vapid::from_secret("another").unwrap().public());
        assert_eq!(b64(&v.public()).len(), 65);
        let a = v.authorization("https://fcm.googleapis.com", 1000);
        let (t, k) = a
            .strip_prefix("vapid t=")
            .unwrap()
            .split_once(", k=")
            .unwrap();
        assert_eq!(k, v.public());
        let (text, signed) = t.rsplit_once('.').unwrap();
        let key = p256::ecdsa::VerifyingKey::from(v.key.public_key());
        let signed = p256::ecdsa::Signature::from_slice(&b64(signed)).unwrap();
        assert!(key.verify(text.as_bytes(), &signed).is_ok());
        let claims: Value = serde_json::from_slice(&b64(text.split_once('.').unwrap().1)).unwrap();
        assert_eq!(claims["aud"], "https://fcm.googleapis.com");
        assert_eq!(claims["exp"], 44_200);
    }

    #[test]
    fn only_the_browsers_own_services_are_called() {
        let ok = |a: &str| push_service(a);
        assert_eq!(
            ok("https://updates.push.services.mozilla.com/wpush/v2/abc").as_deref(),
            Some("https://updates.push.services.mozilla.com")
        );
        assert!(ok("https://fcm.googleapis.com/fcm/send/abc").is_some());
        assert!(ok("https://wns2-par02p.notify.windows.com/w/?token=a").is_some());
        assert!(ok("https://web.push.apple.com/abc").is_some());
        for bad in [
            "http://fcm.googleapis.com/a",
            "https://fcm.googleapis.com:8443/a",
            "https://fcm.googleapis.com.example.com/a",
            "https://example.com/push.apple.com",
            "https://169.254.169.254/latest",
            "https://a@fcm.googleapis.com/a",
            "nothing",
        ] {
            assert_eq!(ok(bad), None, "{bad}");
        }
    }

    #[test]
    fn says_what_inbox_says_in_the_devices_language() {
        let n = Due {
            note: "n1".into(),
            kind: "seat".into(),
            data: json!({ "what": "freed", "workshop": "w1", "workshop_name": "Arduino" }),
            devices: vec![],
        };
        let v = shown(&n, Lang::En);
        assert_eq!(v["title"], "Your seat in \u{2068}Arduino\u{2069} was freed");
        assert_eq!(v["note"], "n1");
        assert_ne!(shown(&n, Lang::Ar)["title"], v["title"]);
        // Firebase only takes text.
        let m = phone_message("t", &v);
        let data = m["message"]["data"].as_object().unwrap();
        assert!(data.values().all(Value::is_string));
    }

    #[test]
    fn a_reminder_has_its_two_answers() {
        let n = Due {
            note: "n1".into(),
            kind: "reminder".into(),
            data: json!({ "workshop": "w1", "title": "Arduino", "workshop_name": "Arduino", "session": "s1",
                "n": 1, "day": "2026-12-08", "starts": "14:00", "room": "A103", "when": "hour" }),
            devices: vec![],
        };
        let v = shown(&n, Lang::En);
        assert_eq!(v["session"], "s1");
        assert_eq!(v["yes"], "I’ll be there");
        assert_eq!(v["no"], "I can’t come");
    }

    #[test]
    fn a_device_that_left_goes_from_the_list() {
        assert_eq!(outcome(201), Outcome::Sent);
        assert_eq!(outcome(410), Outcome::Gone);
        assert_eq!(outcome(404), Outcome::Gone);
        assert_eq!(outcome(413), Outcome::Refused);
        assert_eq!(outcome(429), Outcome::Later);
        assert_eq!(outcome(503), Outcome::Later);
    }
}
