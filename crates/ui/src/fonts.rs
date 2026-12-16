//! The fonts the app admin picked (P0.44), applied to the whole app. Every kind of text
//! has a variable per script (`--f-body`, `--f-body-ar`…, read by `styles/base.css`);
//! this module writes them, with an `@font-face` for each uploaded font in use, into one
//! `<style>` in the page. The last settings seen are kept on the device, so the app opens
//! straight in its fonts; fresh ones from the database apply as soon as they arrive.

use leptos::prelude::*;
use wameedh_supa::fonts::{FontSettings, KINDS, font_url};

const STORE_KEY: &str = "wameedh.fonts";
const STYLE_ID: &str = "wameedh-fonts";

/// The club name's font when it isn't the drawn wordmark: (Latin family, Arabic family)
/// as CSS, for the lockup (see `controls::logo`).
#[derive(Clone, Copy)]
pub struct ClubNameFont(pub RwSignal<Option<(String, String)>>);

/// The CSS name of a kind of text.
fn var_name(kind: &str) -> &'static str {
    match kind {
        "club_name" => "club",
        "large_titles" => "large",
        "headings" => "heading",
        "buttons" => "button",
        "labels" => "label",
        "codes" => "code",
        _ => "body",
    }
}

/// The CSS family for a font, with the bundled one of its script behind it.
pub fn family(s: &FontSettings, font: &str, arabic: bool) -> String {
    let fallback = if arabic {
        "var(--font-arabic)"
    } else {
        "var(--font-latin)"
    };
    match font {
        "plex_sans" => "var(--font-latin)".into(),
        "plex_sans_arabic" => "var(--font-arabic)".into(),
        "plex_mono" => "var(--font-mono)".into(),
        id if s.uploaded(id).is_some() => format!("\"W-{id}\", {fallback}"),
        _ => fallback.into(),
    }
}

/// The style sheet for these settings.
pub fn css(s: &FontSettings) -> String {
    let mut faces = String::new();
    let mut vars = String::new();
    let mut used = Vec::new();
    for kind in KINDS {
        for (script, suffix, arabic) in [("latin", "", false), ("arabic", "-ar", true)] {
            let font = s.font_for(kind, script);
            if kind != "club_name" {
                vars.push_str(&format!(
                    "--f-{}{suffix}: {};",
                    var_name(kind),
                    family(s, &font, arabic)
                ));
            }
            if let Some(f) = s.uploaded(&font)
                && !used.contains(&f.id)
            {
                used.push(f.id.clone());
                faces.push_str(&format!(
                    "@font-face {{ font-family: \"W-{}\"; font-display: swap; src: url(\"{}\") format(\"{}\"); }}\n",
                    f.id,
                    font_url(&f.id),
                    f.format
                ));
            }
        }
    }
    format!("{faces}:root {{ {vars} }}\n")
}

fn stored() -> Option<FontSettings> {
    let raw = web_sys::window()?
        .local_storage()
        .ok()??
        .get_item(STORE_KEY)
        .ok()??;
    serde_json::from_str(&raw).ok()
}

/// Puts these settings in the page and keeps them on the device.
pub fn apply(s: &FontSettings) {
    let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let style = match doc.get_element_by_id(STYLE_ID) {
        Some(el) => el,
        None => {
            let Ok(el) = doc.create_element("style") else {
                return;
            };
            el.set_id(STYLE_ID);
            if let Some(head) = doc.head() {
                let _ = head.append_child(&el);
            }
            el
        }
    };
    style.set_text_content(Some(&css(s)));
    if let Some(club) = use_context::<ClubNameFont>() {
        let latin = s.font_for("club_name", "latin");
        let arabic = s.font_for("club_name", "arabic");
        club.0.set(
            (latin != "wordmark" || arabic != "wordmark")
                .then(|| (family(s, &latin, false), family(s, &arabic, true))),
        );
    }
    if let (Some(st), Ok(json)) = (
        web_sys::window().and_then(|w| w.local_storage().ok().flatten()),
        serde_json::to_string(s),
    ) {
        let _ = st.set_item(STORE_KEY, &json);
    }
}

/// At launch: the fonts last seen on this device, then the database's.
pub fn load() {
    if let Some(s) = stored() {
        apply(&s);
    }
    leptos::task::spawn_local(async move {
        if let Some(supa) = crate::session::supa()
            && let Ok(s) = supa.font_settings().await
        {
            apply(&s);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::fonts::{FontChoice, UploadedFont};

    #[test]
    fn uploaded_fonts_get_a_face_and_plex_behind_them() {
        let s = FontSettings {
            fonts: vec![UploadedFont {
                id: "a1".into(),
                family: "Amiri".into(),
                format: "truetype".into(),
                added_on: "2026-12-15".into(),
                scripts: vec![],
                kinds: vec![],
            }],
            choices: vec![FontChoice {
                kind: "body".into(),
                script: "arabic".into(),
                font: "a1".into(),
            }],
        };
        let c = css(&s);
        assert!(c.contains("@font-face { font-family: \"W-a1\""));
        assert!(c.contains("--f-body-ar: \"W-a1\", var(--font-arabic);"));
        assert!(c.contains("--f-body: var(--font-latin);"));
        assert!(c.contains("--f-code: var(--font-mono);"));
        assert_eq!(c.matches("@font-face").count(), 1);
    }
}
