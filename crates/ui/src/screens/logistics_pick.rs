//! Picking items from a list: the ticked rows of taking back (1193:199230), and Lend's "Add
//! items" (1200:205513), a step that stays open to add several. What is typed stands out in
//! the names; accents and one wrong letter still find it (1200:205915).

use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wameedh_supa::logistics::{Inventory, Item};

use super::logistics_inventory::{comma, with_n};
use super::logistics_photo::ItemPhoto;
use crate::app::Ui;
use crate::controls::{Checkbox, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::Thumbs;
use crate::screens::search::plain;

/// An item to tick, with a line about it. The whole row is the target.
#[component]
pub(super) fn TickRow(
    on: RwSignal<bool>,
    item: String,
    name: String,
    photo: Option<String>,
    thumbs: Thumbs,
    line: Signal<String>,
) -> impl IntoView {
    // The checkbox answers its own clicks.
    let toggle = move |ev: ev::MouseEvent| {
        let own = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|e| e.closest(".check").ok().flatten().is_some());
        if !own {
            on.update(|o| *o = !*o);
        }
    };
    let label = Signal::stored(name.clone());
    view! {
        <div class="ln-pick" on:click=toggle>
            <Checkbox checked=on label=label />
            <span class="ln-line-photo">
                {photo.map(|p| view! { <ItemPhoto item=item photo=p thumbs=thumbs class="lg-photo-row" /> })}
            </span>
            <span class="ln-line-text">
                <span class="t-body-strong lg-name lg-own">{name}</span>
                <span class="t-caption lg-copy">{line}</span>
            </span>
        </div>
    }
}

/// Shorter than this, a wrong letter would find everything.
const FORGIVES: usize = 4;

/// Whether one wrong, missing, extra or swapped letter apart.
fn one_off(a: &[char], b: &[char]) -> bool {
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    match a.len().cmp(&b.len()) {
        std::cmp::Ordering::Equal => {
            a.is_empty()
                || a[1..] == b[1..]
                || (a.len() > 1 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..])
        }
        std::cmp::Ordering::Less => a == &b[1..],
        std::cmp::Ordering::Greater => &a[1..] == b,
    }
}

/// `text` without accents or capitals, each letter with its place in it.
fn folded(text: &str) -> (Vec<char>, Vec<usize>) {
    let mut out = (Vec::new(), Vec::new());
    for (i, c) in text.chars().enumerate() {
        for f in plain(c.encode_utf8(&mut [0; 4])).chars() {
            out.0.push(f);
            out.1.push(i);
        }
    }
    out
}

/// Where the word is in the letters, as typed.
fn exactly(word: &[char], text: &[char]) -> Option<(usize, usize)> {
    let at = text.windows(word.len()).position(|w| w == word)?;
    Some((at, at + word.len()))
}

/// Where a word starts like it, one letter apart.
fn nearly(word: &[char], text: &[char]) -> Option<(usize, usize)> {
    let starts = |i: usize| text[i].is_alphanumeric() && (i == 0 || !text[i - 1].is_alphanumeric());
    let n = word.len();
    if n < FORGIVES {
        return None;
    }
    (0..text.len()).filter(|i| starts(*i)).find_map(|i| {
        let end = (i..text.len())
            .find(|e| !text[*e].is_alphanumeric())
            .unwrap_or(text.len());
        [n, n + 1, n - 1]
            .into_iter()
            .map(|l| i + l)
            .find(|e| *e <= end && one_off(word, &text[i..*e]))
            .map(|e| (i, e))
    })
}

/// Which letters of the name were typed; None when the item isn't what is asked. `forgive`
/// allows one wrong letter in a word.
fn found_in(words: &[Vec<char>], name: &str, code: &str, forgive: bool) -> Option<Vec<bool>> {
    let (letters, places) = folded(name);
    let (code, _) = folded(code);
    let mut said = vec![false; name.chars().count()];
    for w in words {
        let hit = exactly(w, &letters);
        if hit.is_none() && exactly(w, &code).is_some() {
            continue;
        }
        let (from, to) = hit.or_else(|| nearly(w, &letters).filter(|_| forgive))?;
        for p in &places[from..to] {
            said[*p] = true;
        }
    }
    Some(said)
}

/// A name in pieces, those typed and those not.
fn split(name: &str, said: &[bool]) -> Vec<(bool, String)> {
    let mut out: Vec<(bool, String)> = Vec::new();
    for (c, s) in name.chars().zip(said) {
        match out.last_mut() {
            Some((was, l)) if was == s => l.push(c),
            _ => out.push((*s, c.into())),
        }
    }
    out
}

/// A row of the list: the item and which letters of its name were typed.
type Match = (Item, Vec<bool>);

/// What the words find: those picked before first, none left in the cabinet last. A wrong
/// letter is forgiven only when nothing is spelled that way.
fn matches(inv: &Inventory, typed: &str, first: &[String]) -> Vec<Match> {
    let words: Vec<Vec<char>> = typed
        .split_whitespace()
        .map(|w| plain(w).chars().collect())
        .filter(|w: &Vec<char>| !w.is_empty())
        .collect();
    let look = |forgive: bool| -> Vec<Match> {
        inv.items
            .iter()
            .filter_map(|i| Some((i.clone(), found_in(&words, &i.name, &i.code, forgive)?)))
            .collect()
    };
    let mut l = look(false);
    if l.is_empty() {
        l = look(true);
    }
    l.sort_by_key(|(i, _)| (!first.contains(&i.id), i.in_cabinet() == 0));
    l
}

/// The list with its search. `picked` are the items' ids already in the loan.
#[component]
pub(super) fn AddItems(
    #[prop(into)] items: Signal<Option<Inventory>>,
    words: RwSignal<String>,
    #[prop(into)] picked: Signal<Vec<String>>,
    /// Puts one in, or takes it off.
    on_pick: Callback<String>,
    phone: bool,
    thumbs: Thumbs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let first = StoredValue::new(picked.get_untracked());
    let found = Memo::new(move |_| {
        items.with(|inv| {
            let Some(inv) = inv else { return vec![] };
            words.with(|w| first.with_value(|f| matches(inv, w, f)))
        })
    });
    // The row the keyboard is on.
    let at = RwSignal::new(None::<usize>);
    Effect::new(move |_| {
        words.track();
        at.set(None);
    });
    let on = Memo::new(move |_| {
        let at = at.get()?;
        found.with(|l| l.get(at).map(|(i, _)| i.id.clone()))
    });
    let place = NodeRef::<leptos::html::Div>::new();
    let input = move || {
        let i = place.get()?.query_selector("input").ok()??;
        i.dyn_into::<web_sys::HtmlElement>().ok()
    };
    Effect::new(move |was: Option<()>| {
        let Some(i) = input() else { return };
        if was.is_none() {
            for (k, v) in [
                ("role", "combobox"),
                ("aria-expanded", "true"),
                ("aria-autocomplete", "list"),
                ("aria-controls", "ln-add-list"),
            ] {
                let _ = i.set_attribute(k, v);
            }
            // On a phone the keys would cover the list.
            if !phone {
                request_animation_frame(move || {
                    let _ = i.focus();
                });
            }
        }
    });
    Effect::new(move |_| {
        let id = on.get().map(|id| format!("ln-add-{id}"));
        let Some(i) = input() else { return };
        let _ = match &id {
            Some(id) => i.set_attribute("aria-activedescendant", id),
            None => i.remove_attribute("aria-activedescendant"),
        };
        if let Some(row) = id.and_then(|id| document().get_element_by_id(&id)) {
            // Only as far as it takes to see it.
            if let Some(list) = row.parent_element() {
                let (r, l) = (
                    row.get_bounding_client_rect(),
                    list.get_bounding_client_rect(),
                );
                if r.top() < l.top() {
                    row.scroll_into_view_with_bool(true);
                } else if r.bottom() > l.bottom() {
                    row.scroll_into_view_with_bool(false);
                }
            }
        }
    });
    let can = move |i: &Item| i.in_cabinet() > 0 || picked.with_untracked(|p| p.contains(&i.id));
    let keys = move |ev: ev::KeyboardEvent| {
        let n = found.with_untracked(Vec::len);
        match ev.key().as_str() {
            "ArrowDown" if n > 0 => {
                at.update(|a| *a = Some(a.map_or(0, |a| (a + 1).min(n - 1))));
            }
            "ArrowUp" if n > 0 => at.update(|a| *a = a.and_then(|a| a.checked_sub(1))),
            "Enter" => {
                // With something typed, the first one is what is meant.
                let typed = words.with_untracked(|w| !w.trim().is_empty());
                let it = at.get_untracked().or_else(|| typed.then_some(0));
                let it = it.and_then(|at| found.with_untracked(|l| l.get(at).cloned()));
                if let Some((i, _)) = it.filter(|(i, _)| can(i)) {
                    on_pick.run(i.id);
                }
            }
            _ => return,
        }
        ev.prevent_default();
    };
    let row = move |(i, said): Match| {
        let lang = ui.lang.get();
        let typed = said.contains(&true);
        let here = i.in_cabinet();
        let words = if here == 0 {
            t(lang, "ln-none-in", None)
        } else {
            with_n(lang, "inv-here", here)
        };
        let line = format!("{}{}{words}", i.code, comma(lang));
        let id = StoredValue::new(i.id.clone());
        let ticked = Memo::new(move |_| picked.with(|p| id.with_value(|id| p.contains(id))));
        let active = Memo::new(move |_| on.with(|o| id.with_value(|id| o.as_ref() == Some(id))));
        let off = move || here == 0 && !ticked.get();
        let name = split(&i.name, &said)
            .into_iter()
            .map(|(s, part)| view! { <span class:ln-typed-in=s>{part}</span> })
            .collect_view();
        view! {
            <li class="ln-pick ln-add-row" id=format!("ln-add-{}", i.id) role="option" class:ln-add-on=active class:ln-add-off=off
                aria-selected=move || ticked.get().to_string() aria-disabled=move || off().then_some("true")
                on:click=move |_| if !untrack(off) { on_pick.run(id.get_value()) }>
                <span class="check" aria-hidden="true">
                    <span class="check-box" class:check-box-on=ticked>
                        <Show when=move || ticked.get()><IconView icon=Icon::Check size=18 /></Show>
                    </span>
                </span>
                <span class="ln-line-photo">
                    {i.photo.clone().map(|p| view! { <ItemPhoto item=i.id.clone() photo=p thumbs=thumbs class="lg-photo-row" /> })}
                </span>
                <span class="ln-line-text">
                    <span class="t-body-strong lg-name lg-own" class:ln-typed-out=typed>{name}</span>
                    <span class="t-caption lg-copy">{line}</span>
                </span>
            </li>
        }
    };
    view! {
        <div class="ln-add" node_ref=place on:keydown=keys>
            <TextField label=tr("ln-find-item") value=words kind="search" autocomplete="off" />
            <ul class="ln-picks ln-add-list" id="ln-add-list" role="listbox" aria-multiselectable="true" aria-label=tr("ln-add-items")>
                {move || found.get().into_iter().map(row).collect_view()}
            </ul>
            {move || found.with(Vec::is_empty).then(|| view! { <p class="t-caption lg-copy" role="status">{tr("xp-nothing")}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory() -> Inventory {
        let i = |id: &str, name: &str, total: u32| Item {
            id: id.into(),
            code: id.into(),
            name: name.into(),
            total,
            ..Default::default()
        };
        Inventory {
            items: vec![
                i("MCU-006", "Arduino Mega", 0),
                i("MCU-001", "Arduino Uno", 5),
                i("DSP-002", "Écran OLED", 3),
                i("SEN-001", "حساس فوق صوتي", 9),
            ],
            ..Default::default()
        }
    }

    fn found(typed: &str) -> Vec<String> {
        let l = matches(&inventory(), typed, &[]);
        l.into_iter().map(|(i, _)| i.id).collect()
    }

    #[test]
    fn a_wrong_letter_still_finds_it() {
        for typed in [
            "ardiuno", "arduno", "arduinoo", "atduino", "ARDUINO", "ardiu",
        ] {
            assert_eq!(found(typed), ["MCU-001", "MCU-006"], "{typed}");
        }
        assert_eq!(found("ardiuno uno"), ["MCU-001"]);
        assert_eq!(found("ecran"), ["DSP-002"]);
        assert_eq!(found("sen-0"), ["SEN-001"]);
        assert_eq!(
            found("حسس"),
            Vec::<String>::new(),
            "three letters are too few"
        );
        assert_eq!(found("حساش"), ["SEN-001"]);
        assert!(found("raspberry").is_empty());
        assert_eq!(found("").len(), 4);
    }

    #[test]
    fn what_is_typed_stands_out() {
        let l = matches(&inventory(), "ardiuno", &["MCU-006".into()]);
        assert_eq!(l[0].0.id, "MCU-006", "one picked stays on top");
        assert_eq!(
            split(&l[1].0.name, &l[1].1),
            [(true, "Arduino".to_string()), (false, " Uno".to_string())]
        );
        let l = matches(&inventory(), "ecr", &[]);
        assert_eq!(split(&l[0].0.name, &l[0].1)[0].1, "Écr");
    }

    #[test]
    fn one_letter_apart() {
        let c = |s: &str| s.chars().collect::<Vec<_>>();
        for (a, b, yes) in [
            ("motor", "motor", true),
            ("motro", "motor", true),
            ("moter", "motor", true),
            ("moor", "motor", true),
            ("mottor", "motor", true),
            ("mtoro", "motor", false),
            ("mot", "motor", false),
        ] {
            assert_eq!(one_off(&c(a), &c(b)), yes, "{a}");
        }
    }
}
