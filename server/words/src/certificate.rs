//! What one certificate says under the name when it isn't what its design says: "taught
//! Embedded Systems, December 2026". The server prints it and the app shows it.

use serde_json::{Value, json};

/// Puts `line` where the design's own text says what the person did: its zone "line", else
/// the first text that names the workshop or the part. The words take the look the text
/// began with. A page with neither has its text drawn on it, and nothing changes.
pub fn say(layout: &mut Value, line: &str) {
    let at = line_at(layout);
    let zones = layout.get_mut("zones").and_then(Value::as_array_mut);
    let Some(zone) = zones.and_then(|z| z.get_mut(at?)) else {
        return;
    };
    let mut run = match zone["runs"].get(0) {
        Some(r) if r.is_object() => r.clone(),
        _ => json!({}),
    };
    run["text"] = json!(line);
    zone["runs"] = json!([run]);
}

/// Which zone says what the person did, by its place in the list.
pub fn line_at(layout: &Value) -> Option<usize> {
    let zones = layout.get("zones")?.as_array()?;
    let text = |z: &Value| z["kind"] == "text";
    let names = |z: &Value| {
        z["runs"].as_array().is_some_and(|runs| {
            let all: String = runs.iter().filter_map(|r| r["text"].as_str()).collect();
            all.contains("{workshop}") || all.contains("{role}")
        })
    };
    zones
        .iter()
        .position(|z| text(z) && z["id"] == "line")
        .or_else(|| zones.iter().position(|z| text(z) && names(z)))
}

/// Where a certificate's QR leads: the page that checks it, for anyone. The website's own
/// address can send there later; this one works today.
pub fn check_link(code: &str) -> String {
    format!("https://app.wameedh.tech/verify/{code}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_takes_the_place_of_what_the_design_says() {
        let mut page = json!({ "zones": [
            { "id": "name", "kind": "name" },
            { "id": "text-1", "kind": "text", "runs": [{ "text": "Given by the club" }] },
            { "id": "text-2", "kind": "text", "runs": [{ "text": "took part in ", "bold": true }, { "text": "{workshop}" }] },
        ]});
        say(&mut page, "taught Arduino, May 2026");
        assert_eq!(
            page["zones"][2]["runs"],
            json!([{ "text": "taught Arduino, May 2026", "bold": true }])
        );
        assert_eq!(page["zones"][1]["runs"][0]["text"], "Given by the club");

        let mut standard = json!({ "zones": [{ "id": "line", "kind": "text", "runs": [{ "text": "anything" }] }] });
        say(&mut standard, "taught");
        assert_eq!(standard["zones"][0]["runs"][0]["text"], "taught");

        let mut drawn = json!({ "zones": [{ "id": "name", "kind": "name" }] });
        assert_eq!(line_at(&drawn), None);
        let before = drawn.clone();
        say(&mut drawn, "taught");
        assert_eq!(drawn, before);
    }
}
