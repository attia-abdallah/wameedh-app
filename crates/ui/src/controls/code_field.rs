//! Code field (Figma 13:105): six digits in Plex Mono, each in a 48 by 56 box. One real
//! input sits over the boxes, so paste and one-time-code autofill fill all six at once.
//! Digits typed in Arabic-Indic are taken as Western digits (they are what is shown).

use leptos::prelude::*;

use super::text_field::next_id;

pub const CODE_LENGTH: usize = 6;

/// Keeps only digits, as Western digits, at most six.
pub fn normalise_code(raw: &str) -> String {
    raw.chars()
        .filter_map(|c| match c {
            '0'..='9' => Some(c),
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            '\u{06F0}'..='\u{06F9}' => char::from_digit(c as u32 - 0x06F0, 10),
            _ => None,
        })
        .take(CODE_LENGTH)
        .collect()
}

#[component]
pub fn CodeField(
    #[prop(into)] label: Signal<String>,
    value: RwSignal<String>,
    #[prop(into)] helper: Signal<String>,
    #[prop(optional, into)] error: Signal<Option<String>>,
) -> impl IntoView {
    let id = next_id("code");
    let note_id = format!("{id}-note");
    let focused = RwSignal::new(false);
    let has_error = move || error.with(Option::is_some);

    let boxes = (0..CODE_LENGTH)
        .map(|i| {
            let digit = move || value.with(|v| v.chars().nth(i).map(String::from).unwrap_or_default());
            let active = move || focused.get() && !has_error() && value.with(|v| v.chars().count()) == i;
            view! {
                <span class="code-digit t-code-large" class:code-digit-active=active class:code-digit-error=has_error>
                    {digit}
                </span>
            }
        })
        .collect_view();

    view! {
        <div class="code-field">
            <div class="code-digits" dir="ltr">
                {boxes}
                <input
                    id=id
                    class="code-input"
                    type="text"
                    inputmode="numeric"
                    autocomplete="one-time-code"
                    maxlength="6"
                    aria-label=move || label.get()
                    aria-invalid=move || has_error().then_some("true")
                    aria-describedby=note_id.clone()
                    prop:value=move || value.get()
                    on:input=move |ev| value.set(normalise_code(&event_target_value(&ev)))
                    // A new code replaces the old digits: focusing selects them all.
                    on:focus=move |ev| {
                        focused.set(true);
                        if let Some(input) = ev.target().and_then(|t| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlInputElement>(t).ok()) {
                            input.select();
                        }
                    }
                    on:blur=move |_| focused.set(false)
                />
            </div>
            <p id=note_id class="field-note t-caption" class:field-note-error=has_error>
                {move || error.get().unwrap_or_else(|| helper.get())}
            </p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::normalise_code;

    #[test]
    fn keeps_six_western_digits() {
        assert_eq!(normalise_code("48 21-93"), "482193");
        assert_eq!(normalise_code("٤٨٢١٩٣٧"), "482193");
        assert_eq!(normalise_code("۴۸a2"), "482");
    }
}
