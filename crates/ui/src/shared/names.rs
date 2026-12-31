//! What someone is called by, from their whole name; and a name that opens their profile.

use leptos::prelude::*;

/// Opens somebody's profile over the page, by their id and their name (`app/over.rs`).
#[derive(Clone, Copy)]
pub struct OpensPerson(pub Callback<(String, String)>);

/// What stands over the page now: the shells draw it.
#[derive(Clone, Copy)]
pub struct OverPage {
    pub open: Signal<bool>,
    pub screen: Callback<bool, AnyView>,
}

/// Somebody's name. With an account behind it, it opens their profile, and Back comes back to
/// the page as it was. It looks like any name; under the pointer it is underlined. Never inside
/// something that is pressed itself, nor in a window (`Sheet`): the profile opens under those.
#[component]
pub fn PersonName(
    /// None for someone without an account: their name, and nothing to press.
    #[prop(into)]
    id: Option<String>,
    #[prop(into)] name: String,
) -> impl IntoView {
    let opens = use_context::<OpensPerson>();
    match (id.filter(|id| !id.is_empty()), opens) {
        (Some(id), Some(OpensPerson(open))) => {
            let shown = name.clone();
            view! {
                <button type="button" class="person-name" dir="auto"
                    on:click=move |_| open.run((id.clone(), name.clone()))>{shown}</button>
            }
            .into_any()
        }
        _ => view! { <bdi>{name}</bdi> }.into_any(),
    }
}

/// The profile over the page, in the shell's own place: the page under it can't be reached
/// meanwhile, and gets its focus back after.
#[component]
pub fn OverThePage(phone: bool) -> impl IntoView {
    let over = use_context::<OverPage>()?;
    let layer = NodeRef::<leptos::html::Div>::new();
    let from = StoredValue::new_local(None::<web_sys::HtmlElement>);
    let under = move |inert: bool| {
        let Some(el) = layer.get_untracked() else {
            return;
        };
        let all = el.parent_element().map(|p| p.children());
        for i in 0..all.as_ref().map_or(0, web_sys::HtmlCollection::length) {
            if let Some(x) = all.as_ref().and_then(|a| a.item(i))
                && !x.is_same_node(Some(&el))
            {
                let _ = x.toggle_attribute_with_force("inert", inert);
            }
        }
    };
    Effect::new(move |was: Option<bool>| {
        let open = over.open.get();
        if open && was != Some(true) {
            let now = document().active_element();
            from.set_value(now.and_then(|e| wasm_bindgen::JsCast::dyn_into(e).ok()));
            under(true);
            if let Some(el) = layer.get_untracked() {
                let _ = el.focus();
            }
        } else if !open && was == Some(true) {
            under(false);
            if let Some(el) = from.try_update_value(Option::take).flatten() {
                let _ = el.focus();
            }
        }
        open
    });
    Some(view! {
        <div node_ref=layer class="over-page" class:over-page-phone=phone tabindex="-1"
            hidden=move || !over.open.get()>
            {move || over.open.get().then(|| over.screen.run(phone))}
        </div>
    })
}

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
