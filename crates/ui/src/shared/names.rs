//! What someone is called by, from their whole name.

/// "Yasmine Kaci" is "Yasmine" in a sentence. A first name of two words stays whole: "عبد" of
/// "عبد الله عطية" alone isn't anybody's name, nor is "Abd" of "Abd El Kader", nor "Nour" of
/// "Nour El Dine".
pub fn first_name(name: &str) -> &str {
    let name = name.trim();
    // Where each word ends, and the word.
    let mut words = Vec::new();
    let mut from = 0;
    for w in name.split_whitespace().take(4) {
        let at = from + name[from..].find(w).unwrap_or(0);
        from = at + w.len();
        words.push((from, w.to_lowercase()));
    }
    let word = |i: usize| words.get(i).map_or("", |w| w.1.as_str());
    let the = |w: &str| matches!(w, "el" | "al" | "ul" | "ed" | "eddine" | "el-dine");
    let faith = |w: &str| {
        matches!(
            w,
            "eddine" | "edine" | "el-dine" | "ed-dine" | "dine" | "الدين"
        )
    };
    let n = match (word(0), word(1), word(2)) {
        ("abd" | "عبد", "el" | "al" | "ul" | "er" | "es", third) if !third.is_empty() => 3,
        ("abd" | "abdel" | "abdul" | "عبد", second, _) if !second.is_empty() => 2,
        (_, second, third) if the(second) && faith(third) => 3,
        (_, second, _) if faith(second) && second != "dine" => 2,
        _ => 1,
    };
    words.get(n - 1).map_or(name, |w| &name[..w.0])
}

#[cfg(test)]
mod tests {
    use super::first_name;

    #[test]
    fn a_first_name_of_two_words_stays_whole() {
        for (whole, first) in [
            ("Yasmine Kaci", "Yasmine"),
            ("  Lina  Saadi", "Lina"),
            ("Amina", "Amina"),
            ("", ""),
            ("عبد الله عطية", "عبد الله"),
            ("أمينة بلقاسم", "أمينة"),
            ("نور الدين حمدي", "نور الدين"),
            ("Abd El Kader Bouzid", "Abd El Kader"),
            ("Abd Allah", "Abd Allah"),
            ("Abd El", "Abd El"),
            ("Abdallah Attia", "Abdallah"),
            ("Nour El Dine Hamdi", "Nour El Dine"),
            ("Salah Eddine Ziani", "Salah Eddine"),
            ("Karim El Amrani", "Karim"),
        ] {
            assert_eq!(first_name(whole), first, "{whole}");
        }
    }
}
