//! Which way a text somebody wrote is read. `dir="auto"` looks at the first letter only: an
//! Arabic sentence that begins with "ESP32" would be laid out from the left.

/// For `dir`: from the right as soon as there is Arabic in it.
pub fn dir_of(text: &str) -> &'static str {
    let arabic = |c: char| matches!(c, '\u{0620}'..='\u{064A}' | '\u{0671}'..='\u{06D3}');
    if text.chars().any(arabic) {
        "rtl"
    } else {
        "auto"
    }
}

#[cfg(test)]
mod tests {
    use super::dir_of;

    #[test]
    fn arabic_after_a_latin_word_is_still_arabic() {
        assert_eq!(dir_of("ESP32 وحساسات تربة"), "rtl");
        assert_eq!(dir_of("Smart greenhouse"), "auto");
    }
}
