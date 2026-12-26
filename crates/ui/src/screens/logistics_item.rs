//! P9.02 Item (section 335:32496, PC 335:32497, phone 335:35895): its own page, with its
//! photo, what it is, what is in the cabinet and lent, who has it, and everything that
//! happened to it. Write off takes some out of the stock, with the reason (335:33906), and
//! can be undone for 6 seconds.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::logistics::{Event, Field, Happened, Item};

use super::logistics_inventory::{
    InventoryState, InventoryTools, offline_line, one_piece, stock_cards, with_n,
};
use super::logistics_many::{AddMore, HowMany, count};
use super::logistics_notice::{NoticeLine, Said};
use super::logistics_photo::{PhotoActions, PhotoBlock, PhotoForm};
use super::logistics_public::PublicRow;
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Sheet, SkeletonCard, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::media::Thumbs;
use crate::screens::unlock::first_name;
use crate::shared::load::{Load, load_error};
use crate::shared::own_field;

pub type HistoryState = Load<Vec<Event>>;

/// The first letter in capitals: a day starts the sentence in French ("Sam. 12 déc.").
fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// "Lent 2 to Team Volt", and "Hack It 2027. Mon 7 Dec, by Ayoub"; another year says which.
fn event_words(lang: Lang, e: &Event, this_year: i32) -> (String, String) {
    let mut a = FluentArgs::new();
    a.set("n", e.n);
    if let Some(w) = &e.who {
        a.set("who", w.clone());
    }
    let named = e.who.is_some();
    let key = match (e.kind, named) {
        (Happened::Added, _) => "it-ev-added",
        (Happened::Counted, _) => "it-ev-counted",
        (Happened::WrittenOff, _) => "it-ev-written-off",
        (Happened::Lent, true) => "it-ev-lent",
        (Happened::Lent, false) => "it-ev-lent-alone",
        (Happened::Back, true) => "it-ev-back",
        (Happened::Back, false) => "it-ev-back-alone",
        (Happened::Pardoned, true) => "it-ev-pardoned",
        (Happened::Pardoned, false) => "it-ev-pardoned-alone",
        (Happened::Corrected, true) => "it-ev-corrected",
        (Happened::Corrected, false) => "it-ev-corrected-alone",
        (Happened::Undone, _) => "it-ev-undone",
    };
    let title = t(lang, key, Some(&a));
    let said = |on: &str| {
        Day::parse(on).map_or(String::new(), |d| {
            if d.year == this_year {
                d.short_with_weekday(lang)
            } else {
                d.format_with_weekday(lang)
            }
        })
    };
    let day = capital(&said(&e.on));
    let when = match &e.by {
        Some(by) => {
            let mut a = FluentArgs::new();
            a.set("day", day);
            a.set("by", first_name(by));
            let key = if e.kind == Happened::Back {
                "it-ev-to"
            } else {
                "it-ev-by"
            };
            t(lang, key, Some(&a))
        }
        None => day,
    };
    let note = match (e.kind, &e.note, e.was) {
        (Happened::Added | Happened::Undone, Some(file), _) => {
            let mut a = FluentArgs::new();
            a.set("file", file.clone());
            Some(t(lang, "it-ev-file", Some(&a)))
        }
        // In its own direction, inside the line.
        (_, Some(n), _) => Some(format!("\u{2068}{}\u{2069}", n.trim_end_matches('.'))),
        (Happened::Corrected, None, _) => e.of.as_deref().map(|of| {
            let mut a = FluentArgs::new();
            a.set("day", said(of));
            t(lang, "it-ev-of", Some(&a))
        }),
        (Happened::Counted, None, Some(was)) => Some(with_n(lang, "it-ev-was", was)),
        _ => None,
    };
    let caption = note
        .into_iter()
        .chain([when])
        .collect::<Vec<_>>()
        .sentences();
    (title, caption)
}

/// The address a field holds, when that is all it holds: "ww1.microchip.com/uno.pdf".
fn link(value: &str) -> Option<String> {
    let v = value.trim();
    let bare = v
        .strip_prefix("https://")
        .or_else(|| v.strip_prefix("http://"));
    let rest = bare.unwrap_or(v);
    let host = rest.split(['/', '?', '#']).next()?;
    let end = host.rsplit_once('.')?.1;
    let is_host = host
        .chars()
        .all(|c| c.is_alphanumeric() || ".-".contains(c))
        && end.len() >= 2
        && end.chars().all(char::is_alphabetic);
    let sure = bare.is_some() || host.starts_with("www.") || rest.len() > host.len();
    (is_host && sure && !v.contains(char::is_whitespace)).then(|| match bare {
        Some(_) => v.to_string(),
        None => format!("https://{v}"),
    })
}

/// The item's own rows (R78), here and in the panel beside the list; an address opens.
pub(super) fn own_fields(lang: Lang, fields: &[Field]) -> Option<impl IntoView + use<>> {
    let rows: Vec<_> = fields
        .iter()
        .filter(|f| !f.value.is_empty())
        .map(|f| {
            let value = own_field::said(lang, f.kind, &f.value);
            let shown = match link(&value) {
                Some(href) => {
                    // A long address breaks after a slash, not inside a name.
                    let parts: Vec<_> = value
                        .split_inclusive('/')
                        .map(|p| view! { {p.to_string()}<wbr /> })
                        .collect();
                    view! {
                        <a class="lg-link" href=href target="_blank" rel="noopener noreferrer"><bdi dir="ltr">{parts}</bdi></a>
                    }
                    .into_any()
                }
                None => value.into_any(),
            };
            view! {
                <div>
                    <dt class="t-label lg-copy lg-own">{f.name.clone()}</dt>
                    <dd class="t-body lg-own">{shown}</dd>
                </div>
            }
        })
        .collect();
    (!rows.is_empty()).then(|| view! { <dl class="lg-fields">{rows}</dl> })
}

/// What the page asks for.
#[derive(Clone, Copy)]
pub struct ItemActions {
    /// How many, and why.
    pub write_off: Callback<(u32, String)>,
    pub undo: Callback<u32>,
    pub on_retry: Callback<()>,
    pub history_retry: Callback<()>,
    pub on_back: Callback<()>,
    /// Opens the file a line of the history came from.
    pub file: Option<Callback<String>>,
}

#[component]
pub fn ItemPage(
    #[prop(into)] state: Signal<InventoryState>,
    #[prop(into)] item: Signal<String>,
    #[prop(into)] history: Signal<HistoryState>,
    said: Signal<Said>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] read_at: Signal<String>,
    tools: InventoryTools,
    thumbs: Thumbs,
    form: PhotoForm,
    photo: PhotoActions,
    actions: ItemActions,
    /// The debug pages: "photo", "menu", "addmore", or the write off's ("writeoff" and on).
    #[prop(optional)]
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let found = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => item.with(|id| inv.item(id).cloned()),
            _ => None,
        })
    });
    let here = Memo::new(move |_| found.with(Option::is_some));
    let edits =
        Memo::new(move |_| state.with(|s| matches!(s, InventoryState::Ready(i) if i.edits)));
    let category = move || {
        state.with(|s| match s {
            InventoryState::Ready(inv) => found.with(|i| {
                i.as_ref()
                    .and_then(|i| inv.category_of(i))
                    .map(|c| c.name.clone())
            }),
            _ => None,
        })
    };
    let id = move || item.get_untracked();
    let photo_menu = RwSignal::new(start == "photo");
    let menu = RwSignal::new(start == "menu");
    let writing = RwSignal::new(matches!(start, "writeoff" | "writeall" | "noreason"));
    let adding = RwSignal::new(start == "addmore");
    // Only what is in the cabinet can be written off.
    let can_write = Memo::new(move |_| {
        edits.get() && found.with(|i| i.as_ref().is_some_and(|i| i.in_cabinet() > 0))
    });
    let write = Callback::new(move |_| {
        menu.set(false);
        writing.set(true);
    });
    let can_add =
        Memo::new(move |_| edits.get() && tools.add_more.is_some() && found.with(Option::is_some));
    let more = Callback::new(move |_| {
        menu.set(false);
        adding.set(true);
    });
    let on_item = move |go: Callback<String>| Callback::new(move |_| go.run(id()));

    let events = move || {
        let lang = ui.lang.get();
        let rows = match history.get() {
            Load::Loading => {
                return view! {
                    <div class="lg-history" aria-busy="true">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }
                .into_any();
            }
            Load::Error(code) => {
                return load_error(
                    lang,
                    "it-history-error",
                    one_piece(&code),
                    actions.history_retry,
                );
            }
            Load::Ready(l) => l,
        };
        let year = js_sys::Date::new_0().get_full_year() as i32;
        let rows = rows
            .iter()
            .map(|e| {
                let (title, caption) = event_words(lang, e, year);
                let words = view! { <span class="t-body">{title}</span><span class="t-caption lg-copy">{caption}</span> };
                match e.file.clone().zip(actions.file) {
                    Some((file, go)) => view! {
                        <li><button type="button" class="lg-line lg-history-file" on:click=move |_| go.run(file.clone())>
                            <span class="lg-line-text">{words}</span><IconView icon=Icon::Chevron size=24 />
                        </button></li>
                    }
                    .into_any(),
                    None => view! { <li>{words}</li> }.into_any(),
                }
            })
            .collect_view();
        view! { <ol class="lg-history">{rows}</ol> }.into_any()
    };
    let words = move || {
        let i = found.get()?;
        Some(view! {
            <p class="lg-code lg-own">{i.code.clone()}</p>
            <h1 class="t-large-title lg-own">{i.name.clone()}</h1>
            {category().map(|c| view! { <p class="t-body lg-copy lg-own">{c}</p> })}
            {i.description.clone().map(|d| view! { <p class="t-body lg-description lg-own">{d}</p> })}
            {own_fields(ui.lang.get(), &i.fields)}
        })
    };
    let stock = move || {
        found
            .get()
            .map(|i| stock_cards(ui.lang.get(), &i, tools.loan))
    };
    let public = tools
        .public
        .map(|list| view! { <PublicRow list=list item=item offline=offline /> });
    let lend = move || {
        tools.lend.filter(|_| edits.get()).map(
            |go| view! { <Button label=tr("inv-lend") disabled=offline on_click=on_item(go) /> },
        )
    };
    let edit = move || {
        tools.edit.filter(|_| edits.get()).map(|go| {
            view! { <Button label=tr("inv-edit") kind=ButtonKind::Secondary disabled=offline on_click=on_item(go) /> }
        })
    };
    let picture = view! {
        <PhotoBlock item=found.into() edits=edits offline=offline phone=phone thumbs=thumbs form=form photo=photo
            menu=photo_menu class="lg-photo-item" />
    };
    let whole = if phone {
        view! {
            {picture}
            {words}
            {stock}
            {public}
            <h2 class="t-label lg-copy">{tr("it-history")}</h2>
            {events}
        }
        .into_any()
    } else {
        view! {
                <div class="lg-item">
                    <div class="lg-item-what">
                        {picture}
                        {words}
                        {move || edits.get().then(|| view! {
                            <div class="lg-actions">
                                {lend}
                                {edit}
                                {move || can_add.get().then(|| view! {
                                    <Button label=tr("it-add-more") kind=ButtonKind::Quiet disabled=offline on_click=more />
                                })}
                                {move || can_write.get().then(|| view! {
                                    <Button label=tr("it-write-off") kind=ButtonKind::Quiet disabled=offline on_click=write />
                                })}
                            </div>
                        })}
                    </div>
                    <div class="lg-item-more">
                        {stock}
                        {public}
                        <h2 class="t-label lg-copy">{tr("it-history")}</h2>
                        {events}
                    </div>
                </div>
            }
            .into_any()
    };
    let instead = move || {
        let lang = ui.lang.get();
        if here.get() {
            return None;
        }
        Some(match state.get() {
            InventoryState::Loading => view! {
                <div class="lg-loading" aria-busy="true">
                    <SkeletonCard />
                    {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            InventoryState::Error(code) => {
                load_error(lang, "inv-error-title", one_piece(&code), actions.on_retry)
            }
            InventoryState::Ready(_) => view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "it-gone", None) body=t(lang, "it-gone-body", None)
                    action=Box::new(move || view! {
                        <Button label=tr("it-to-inventory") kind=ButtonKind::Secondary on_click=actions.on_back />
                    }.into_any()) />
            }
            .into_any(),
        })
    };
    let menu_row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body" on:click=move |_| go.run(())>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let head = if phone {
        view! {
            <nav class="lg-nav lg-nav-ends">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back />
                {move || ((can_write.get() || can_add.get()) && !offline.get()).then(|| view! {
                    <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                        <IconButton icon=Icon::More label=tr("inv-more") on_click=Callback::new(move |_| menu.update(|o| *o = !*o)) />
                        <Show when=move || menu.get()>
                            <div class="menu-away" on:click=move |_| menu.set(false)></div>
                            <div class="menu md-menu lg-menu" role="menu" aria-label=tr("inv-more")>
                                {move || can_add.get().then(|| menu_row("it-add-more", more))}
                                {move || can_write.get().then(|| menu_row("it-write-off", write))}
                            </div>
                        </Show>
                    </span>
                })}
            </nav>
        }
        .into_any()
    } else {
        view! {
            <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back /></nav>
        }
        .into_any()
    };
    let foot = move || {
        (phone && here.get() && edits.get() && (tools.lend.is_some() || tools.edit.is_some()))
            .then(|| view! { <div class="lg-foot">{edit}{lend}</div> })
    };
    view! {
        <div class="lg" class:lg-phone=phone class:lg-full=phone>
            <div class="lg-main">
                {head}
                <NoticeLine said=said on_undo=actions.undo here=Signal::derive(move || Some(item.get())) />
                {offline_line(ui, offline, read_at, here.into(), "inv-offline")}
                {instead}
                <div style:display=move || if here.get() { "contents" } else { "none" }>{whole}</div>
            </div>
            {foot}
        </div>
        <WriteOff item=found.into() open=writing on_write=actions.write_off start=start />
        {tools.add_more.map(|go| view! { <AddMore item=found open=adding on_add=go /> })}
    }
}

/// Write off (335:33906): how many of those in the cabinet, and why.
#[component]
fn WriteOff(
    item: Signal<Option<Item>>,
    open: RwSignal<bool>,
    on_write: Callback<(u32, String)>,
    /// The debug pages: "writeoff" has a reason typed, "writeall" asked for more than there
    /// are too, "noreason" was pressed without one.
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let n = RwSignal::new(if start == "writeall" { "30" } else { "1" }.to_string());
    let capped = RwSignal::new(false);
    #[cfg(debug_assertions)]
    let typed = if matches!(start, "writeoff" | "writeall") {
        super::logistics_sample::burnt(ui.lang.get_untracked())
    } else {
        String::new()
    };
    #[cfg(not(debug_assertions))]
    let typed = String::new();
    let why = RwSignal::new(typed);
    let tried = RwSignal::new(start == "noreason");
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if now && was == Some(false) {
            n.set("1".into());
            capped.set(false);
            why.set(String::new());
            tried.set(false);
        }
        now
    });
    let here = Memo::new(move |_| item.with(|i| i.as_ref().map_or(0, Item::in_cabinet)));
    let many = Signal::derive(move || count(n));
    let only = Signal::derive(move || {
        if capped.get() {
            with_n(ui.lang.get(), "ln-only-here", here.get())
        } else {
            String::new()
        }
    });
    let missing = Signal::derive(move || {
        let lang = ui.lang.get();
        why.with(|w| {
            if tried.get() && w.trim().is_empty() {
                Some(t(lang, "it-why-missing", None))
            } else if w.trim().chars().count() > 200 {
                Some(with_n(lang, "itf-too-long", 200))
            } else {
                None
            }
        })
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "name",
            item.with(|i| i.as_ref().map(|i| i.name.clone()).unwrap_or_default()),
        );
        t(ui.lang.get(), "it-write-off-name", Some(&a))
    });
    let go = Callback::new(move |_| {
        tried.set(true);
        if missing.with_untracked(Option::is_none) && many.get_untracked() > 0 {
            open.set(false);
            on_write.run((many.get_untracked(), why.get_untracked().trim().to_string()));
        }
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=Signal::derive(move || match many.get() {
                    0 => t(ui.lang.get(), "it-write-off", None),
                    n => with_n(ui.lang.get(), "it-write-off-n", n),
                }) kind=ButtonKind::Destructive disabled=Signal::derive(move || many.get() == 0) on_click=go />
            }.into_any())>
            <p class="t-caption">{tr("it-write-off-what")}</p>
            <form on:submit=move |ev| { ev.prevent_default(); go.run(()) }>
                <HowMany label=tr("it-how-many") n=n most=Signal::derive(move || Some(here.get())) capped=capped says=only />
            </form>
            <form on:submit=move |ev| { ev.prevent_default(); go.run(()) }>
                <TextField label=tr("it-why") value=why error=missing autocomplete="off" />
            </form>
            {move || missing.with(Option::is_none).then(|| view! {
                <p class="t-caption">{with_n(ui.lang.get(), "it-left-after", here.get().saturating_sub(many.get()))}</p>
            })}
        </Sheet>
    }
}

/// Debug pages: `#it-*`, with Figma's samples.
#[cfg(debug_assertions)]
#[component]
pub fn ItemPreview(state: String) -> impl IntoView {
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut inv = sample::inventory(lang, if state == "long" { "long" } else { "full" });
    let id = match state.as_str() {
        "nolent" => "MCU-003",
        "bare" => "MCU-004",
        // Few enough to pick from a menu.
        "writefew" => "MCU-002",
        _ => "MCU-001",
    };
    // P9.01 draws this loan without its reason; its own page has it.
    for i in inv.items.iter_mut().filter(|i| i.id == "MCU-004") {
        i.who[0].purpose = sample::history(lang, "MCU-004")[0].note.clone();
    }
    let said = match state.as_str() {
        "writtenoff" => {
            for i in inv.items.iter_mut().filter(|i| i.id == id) {
                i.total -= 1;
            }
            Some((
                Notice::WrittenOff {
                    item: id.into(),
                    name: "Arduino Uno".into(),
                    n: 1,
                    left: 11,
                },
                Some(1),
            ))
        }
        "added" => {
            for i in inv.items.iter_mut().filter(|i| i.id == id) {
                i.total += 1;
            }
            Some((
                Notice::Added {
                    item: id.into(),
                    name: "Arduino Uno".into(),
                    n: 1,
                    here: 13,
                },
                Some(1),
            ))
        }
        "notadded" => Some((
            Notice::NotAdded {
                item: id.into(),
                name: "Arduino Uno".into(),
                code: "D-500".into(),
            },
            None,
        )),
        "notsaved" => Some((
            Notice::NotWrittenOff {
                item: id.into(),
                name: "Arduino Uno".into(),
                code: "D-500".into(),
            },
            None,
        )),
        _ => None,
    };
    if state == "fields" {
        sample::with_fields(lang, &mut inv);
    }
    inv.edits = state != "view";
    let gone = state == "gone";
    let st = match state.as_str() {
        "loading" => InventoryState::Loading,
        "error" => InventoryState::Error("D-503".into()),
        _ => InventoryState::Ready(inv),
    };
    let history = match state.as_str() {
        "historyloading" => Load::Loading,
        "historyerror" => Load::Error("D-503".into()),
        "added" => {
            let mut l = sample::history(lang, id);
            l[0].kind = Happened::Added;
            l[0].note = None;
            Load::Ready(l)
        }
        _ => Load::Ready(sample::history(lang, id)),
    };
    let start: &'static str = match state.as_str() {
        "photo" => "photo",
        "menu" => "menu",
        "writeoff" | "writefew" => "writeoff",
        "writeall" => "writeall",
        "addmore" => "addmore",
        "noreason" => "noreason",
        _ => "",
    };
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let tools = InventoryTools {
        lend: (state != "view").then_some(with),
        edit: Some(with),
        loan: Some(with),
        add_more: Some(Callback::new(|_| ())),
        public: super::logistics_public::sample(&state),
        ..Default::default()
    };
    let photo = PhotoActions {
        save: Callback::new(|_| ()),
        send: with,
        remove: with,
        undo: with,
    };
    let actions = ItemActions {
        write_off: Callback::new(|_| ()),
        undo: Callback::new(|_| ()),
        on_retry: nothing,
        history_retry: nothing,
        on_back: nothing,
        file: Some(with),
    };
    let form = PhotoForm::new();
    let thumbs = sample::thumbs();
    let offline = state == "offline";
    let (st, history, said) = (
        StoredValue::new(st),
        StoredValue::new(history),
        StoredValue::new(said),
    );
    let page = move |phone: bool| {
        view! {
            <ItemPage state=Signal::stored(st.get_value()) item=Signal::stored(if gone { "x" } else { id }.to_string())
                history=Signal::stored(history.get_value()) said=Signal::stored(said.get_value()) phone=phone
                offline=Signal::stored(offline) read_at=Signal::stored("10:42".to_string())
                tools=tools thumbs=thumbs form=form photo=photo actions=actions start=start />
        }
        .into_any()
    };
    sample::full(page)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }
    fn words(lang: Lang, e: &Event) -> (String, String) {
        let (a, b) = event_words(lang, e, 2026);
        (bare(a), bare(b))
    }

    #[test]
    fn the_history_says_who_and_when() {
        let mut e = Event {
            kind: Happened::WrittenOff,
            n: 1,
            was: None,
            who: None,
            note: Some("Burnt at the open day.".into()),
            by: Some("Ayoub Bensalem".into()),
            on: "2026-12-12".into(),
            file: None,
            of: None,
        };
        let say = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            words(Lang::En, &e),
            say(
                "Written off, 1",
                "Burnt at the open day. Sat 12 Dec, by Ayoub"
            )
        );
        assert_eq!(
            words(Lang::Fr, &e).1,
            "Burnt at the open day. Sam. 12 déc., par Ayoub"
        );
        e.kind = Happened::Back;
        e.who = Some("Karim Bouzid".into());
        e.note = None;
        assert_eq!(
            words(Lang::En, &e),
            say("Karim Bouzid gave back 1", "Sat 12 Dec, to Ayoub")
        );
        e.kind = Happened::Added;
        e.note = Some("stock-2026.xlsx".into());
        e.by = None;
        assert_eq!(
            words(Lang::En, &e),
            say("Added, 1", "From the file stock-2026.xlsx. Sat 12 Dec")
        );
        e.kind = Happened::Undone;
        assert_eq!(words(Lang::En, &e).0, "Taken out again with its file, 1");
        e.kind = Happened::Corrected;
        e.note = None;
        e.who = Some("Amina Belkacem".into());
        e.of = Some("2026-12-06".into());
        assert_eq!(
            words(Lang::En, &e),
            say(
                "Corrected: Amina Belkacem still has 1",
                "Take back of Sun 6 Dec. Sat 12 Dec"
            )
        );
        e.kind = Happened::Counted;
        e.was = Some(3);
        assert_eq!(words(Lang::En, &e).1, "There were 3. Sat 12 Dec");
    }

    #[test]
    fn an_address_opens() {
        let l = |s: &str| link(s);
        assert_eq!(
            l("ww1.microchip.com/uno.pdf").as_deref(),
            Some("https://ww1.microchip.com/uno.pdf")
        );
        assert_eq!(l("https://a.dz").as_deref(), Some("https://a.dz"));
        assert_eq!(l("www.igee.dz").as_deref(), Some("https://www.igee.dz"));
        for no in [
            "3.3 V",
            "3.3V/5V",
            "uno.pdf",
            "see www.a.dz",
            "javascript:alert.com/x",
            "",
        ] {
            assert_eq!(l(no), None, "{no}");
        }
    }
}
