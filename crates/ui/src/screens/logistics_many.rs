//! How many: writing off, adding more, lending and taking back all ask it the same way. Up to
//! 10 it is a menu; more is typed, and what is typed never passes what there is (24 Dec).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wameedh_supa::logistics::Item;

use super::logistics_inventory::with_n;
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Select, SelectOption, Sheet, TextField};
use crate::i18n::t;

/// A menu has at most this many numbers.
const MENU: u32 = 10;
/// The most the database keeps of one item.
const LIMIT: u32 = 1_000_000;

/// What was typed as a number, and whether it was more than there is.
fn settled(typed: &str, most: u32) -> (String, bool) {
    let digits: String = typed
        .chars()
        .filter_map(|c| match c {
            '\u{0660}'..='\u{0669}' => char::from_digit(c as u32 - 0x0660, 10),
            c => c.is_ascii_digit().then_some(c),
        })
        .collect();
    if digits.is_empty() {
        return (digits, false);
    }
    match digits.parse::<u32>() {
        Ok(n) if n <= most => (n.to_string(), false),
        _ => (most.to_string(), true),
    }
}

/// "1" to `most`, for a Select.
fn numbers(from: u32, most: u32) -> Vec<SelectOption> {
    (from..=most)
        .map(|i| SelectOption {
            value: i.to_string(),
            label: i.to_string(),
        })
        .collect()
}

pub(super) fn count(n: RwSignal<String>) -> u32 {
    n.with(|n| n.parse().unwrap_or(0))
}

#[component]
pub(super) fn HowMany(
    #[prop(into)] label: Signal<String>,
    n: RwSignal<String>,
    /// 1, or 0 where none is an answer.
    #[prop(default = 1)]
    from: u32,
    /// None: as many as wanted.
    #[prop(optional, into)]
    most: Signal<Option<u32>>,
    /// More than there are was asked, so it is all of them.
    capped: RwSignal<bool>,
    /// Under the box.
    #[prop(optional, into)]
    says: Signal<String>,
    /// It can't change.
    #[prop(optional)]
    fixed: bool,
) -> impl IntoView {
    let limit = Memo::new(move |_| most.get().unwrap_or(LIMIT));
    let settle = move |typed: &str| {
        let (now, over) = settled(typed, limit.get_untracked());
        // All of them is still all of them.
        if over || now != limit.get_untracked().to_string() {
            capped.set(over);
        }
        if n.with_untracked(|n| *n != now) {
            n.set(now.clone());
        }
        now
    };
    // Fewer are left than when it was picked.
    Effect::new(move |_| {
        limit.track();
        let typed = n.get();
        settle(&typed);
    });
    let options = Signal::derive(move || numbers(from, limit.get()));
    let types = Memo::new(move |_| !fixed && most.get().is_none_or(|m| m > MENU));
    move || {
        if !types.get() {
            return view! {
                <Select label=label options=options value=n disabled=fixed />
                {move || says.with(|s| !s.is_empty()).then(|| view! { <p class="t-caption" role="status">{says}</p> })}
            }
            .into_any();
        }
        view! {
            <div class="ln-typed"
                on:input=move |ev| {
                    // The box itself: a letter typed leaves the number as it was, so nothing
                    // else would take it out.
                    if let Some(i) = ev.target().and_then(|t| t.dyn_into::<web_sys::HtmlInputElement>().ok()) {
                        let typed = i.value();
                        let now = settle(&typed);
                        if now != typed { i.set_value(&now); }
                    }
                }
                on:focusout=move |_| if untrack(|| count(n)) < from || n.with_untracked(String::is_empty) { n.set(from.to_string()) }>
                <TextField label=label value=n helper=says inputmode="numeric" autocomplete="off" />
            </div>
        }
        .into_any()
    }
}

/// Add more (1067:491594): how many, and what that makes.
#[component]
pub(super) fn AddMore(
    #[prop(into)] item: Signal<Option<Item>>,
    open: RwSignal<bool>,
    on_add: Callback<(String, u32)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let n = RwSignal::new("1".to_string());
    let capped = RwSignal::new(false);
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if now && was == Some(false) {
            n.set("1".into());
            capped.set(false);
        }
        now
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "name",
            item.with(|i| i.as_ref().map(|i| i.name.clone()).unwrap_or_default()),
        );
        t(ui.lang.get(), "itf-add-to", Some(&a))
    });
    let most = Signal::derive(move || {
        item.with(|i| i.as_ref().map(|i| LIMIT.saturating_sub(i.total)))
            .or(Some(LIMIT))
    });
    let after = move || {
        let here = item.with(|i| i.as_ref().map_or(0, Item::in_cabinet));
        with_n(ui.lang.get(), "it-after-adding", here + count(n))
    };
    let go = Callback::new(move |_| {
        let many = untrack(|| count(n));
        let id = item.with_untracked(|i| i.as_ref().map(|i| i.id.clone()));
        if let Some(id) = id.filter(|_| many > 0) {
            open.set(false);
            on_add.run((id, many));
        }
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=Signal::derive(move || match count(n) {
                    0 => t(ui.lang.get(), "itf-add", None),
                    n => with_n(ui.lang.get(), "it-add-n", n),
                }) disabled=Signal::derive(move || count(n) == 0) on_click=go />
            }.into_any())>
            <form on:submit=move |ev| { ev.prevent_default(); go.run(()) }>
                <HowMany label=tr("it-how-many") n=n most=most capped=capped />
            </form>
            <p class="t-caption" role="status">{after}</p>
        </Sheet>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_never_passes_what_there_is() {
        let s = |typed: &str| settled(typed, 26);
        assert_eq!(s("5"), ("5".into(), false));
        assert_eq!(s("26"), ("26".into(), false));
        assert_eq!(s("30"), ("26".into(), true));
        assert_eq!(s("99999999999999"), ("26".into(), true));
        assert_eq!(s("-1 a"), ("1".into(), false), "only its digits");
        assert_eq!(s("007"), ("7".into(), false));
        assert_eq!(s("١٢"), ("12".into(), false), "typed in Arabic");
        assert_eq!(s("x"), (String::new(), false));
    }
}
