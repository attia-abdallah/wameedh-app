//! P1.15: a session's text and what is attached to it (Figma 1238:58375 on, PC 1238:60415):
//! the formatted text editor, the files and links in one card, each with a cross, then
//! "Attach a file or a GitHub link". A file goes to the club's Drive as soon as it is chosen
//! and belongs to the session once the session is saved.

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::session_content::{Attached, Limits};
use wameedh_supa::text::{Block, is_safe_link};

use crate::app::Ui;
use crate::controls::rich_dom::link_for;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichText, RowEnd, Sheet, TextField,
    TextFiles, sending, too_big,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificate_design::size_words;
use crate::screens::shell::use_pc;

/// How a file is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Going {
    /// On the Drive, or a link.
    There,
    Sending(u8),
    NotSent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub key: u32,
    pub of: Attached,
    pub going: Going,
}

/// The content of the session being edited.
#[derive(Clone, Copy)]
pub struct ContentForm {
    pub body: RwSignal<Vec<Block>>,
    pub files: RwSignal<Vec<Row>>,
    pub failed: RwSignal<Option<String>>,
    pub limits: RwSignal<Limits>,
    keys: StoredValue<u32>,
    /// A drawn state of the text, on the debug pages.
    pub start: StoredValue<Option<&'static str>>,
}

impl ContentForm {
    pub fn new() -> Self {
        Self {
            body: RwSignal::new(Vec::new()),
            files: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
            limits: RwSignal::new(Limits::default()),
            keys: StoredValue::new(0),
            start: StoredValue::new(None),
        }
    }

    pub fn fill(&self, body: Option<Vec<Block>>, files: Option<Vec<Attached>>) {
        self.body.set(body.unwrap_or_default());
        self.failed.set(None);
        self.files.set(Vec::new());
        for f in files.unwrap_or_default() {
            self.add(f, Going::There);
        }
    }

    pub fn add(&self, of: Attached, going: Going) -> u32 {
        let key = self
            .keys
            .try_update_value(|k| {
                *k += 1;
                *k
            })
            .unwrap_or_default();
        self.files.update(|v| v.push(Row { key, of, going }));
        key
    }

    /// The text as it is saved; not a text a newer app wrote, which this one can't hold.
    pub fn text(&self) -> Option<Vec<Block>> {
        let b = self.body.get_untracked();
        (!b.contains(&Block::Unknown)).then_some(b)
    }

    pub fn attached(&self) -> Vec<Attached> {
        self.files.with_untracked(|v| {
            v.iter()
                .filter(|r| r.going == Going::There)
                .map(|r| r.of.clone())
                .collect()
        })
    }

    pub fn is_sending(&self) -> bool {
        self.files
            .with(|v| v.iter().any(|r| matches!(r.going, Going::Sending(_))))
    }

    /// Says something about one still in the list. Whether it still was.
    pub fn say(&self, key: u32, f: impl FnOnce(&mut Row)) -> bool {
        self.files
            .try_update(|v| match v.iter_mut().find(|r| r.key == key) {
                Some(r) => {
                    f(r);
                    true
                }
                None => false,
            })
            .unwrap_or(false)
    }
}

impl Default for ContentForm {
    fn default() -> Self {
        Self::new()
    }
}

/// What sends a session's files, given by the page.
#[derive(Clone, Copy)]
pub struct SessionFiles {
    pub text: TextFiles,
    /// The row it has in the form, and the file.
    pub attach: Callback<(u32, web_sys::File)>,
}

/// "PDF", "ZIP", "C file": what a file is, by its name's ending.
fn kind_words(lang: Lang, name: &str) -> Option<String> {
    let end = name.rsplit_once('.')?.1;
    if end.is_empty() || end.len() > 5 || !end.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let known = end.to_ascii_uppercase();
    let code = [
        "C", "H", "CPP", "HPP", "CC", "INO", "PY", "RS", "S", "ASM", "M", "V", "VHD", "SV", "JS",
        "TS", "JAVA", "SH", "TXT",
    ];
    if !code.contains(&known.as_str()) {
        return Some(known);
    }
    let mut a = FluentArgs::new();
    a.set("kind", known);
    Some(t(lang, "sf-file-kind", Some(&a)))
}

/// "wameedh/embedded-systems" for a repository, the address without its https for the rest.
pub fn link_name(link: &str) -> String {
    let short = link
        .trim_start_matches("https://")
        .trim_start_matches("http://")
        .trim_start_matches("www.")
        .trim_end_matches('/');
    match short.strip_prefix("github.com/") {
        Some(rest) => rest.split('/').take(2).collect::<Vec<_>>().join("/"),
        None => short.to_string(),
    }
}

/// A repository, or anything else on GitHub.
pub fn is_github(f: &Attached) -> bool {
    f.link
        .as_ref()
        .is_some_and(|l| l.contains("://github.com/") || l.contains("://www.github.com/"))
}

/// What the line under a name says: "PDF, 31 pages", "ZIP, 2.1 MB", "GitHub".
pub fn caption(lang: Lang, f: &Attached) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    if f.link.is_some() {
        return if is_github(f) {
            "GitHub".into()
        } else {
            t(lang, "own-link", None)
        };
    }
    let last = match f.pages {
        Some(n) => {
            let mut a = FluentArgs::new();
            a.set("n", n);
            Some(t(lang, "sf-pages", Some(&a)))
        }
        None => f.size.map(|s| size_words(lang, s as f64)),
    };
    let kind = f.name.as_deref().and_then(|n| kind_words(lang, n));
    kind.into_iter().chain(last).collect::<Vec<_>>().join(sep)
}

/// How many pages a PDF says it has; none when it keeps that packed.
pub fn pdf_pages(bytes: &[u8]) -> Option<u32> {
    let find = |from: usize, what: &[u8]| {
        bytes
            .get(from..)?
            .windows(what.len())
            .position(|w| w == what)
            .map(|p| p + from)
    };
    let mut most = None;
    let mut at = 0;
    while let Some(p) = find(at, b"/Pages") {
        at = p + 6;
        // "/Type /Pages", not the catalogue's "/Pages 2 0 R".
        let before = bytes[..p].trim_ascii_end();
        if !before.ends_with(b"/Type") {
            continue;
        }
        let from = before
            .windows(4)
            .rposition(|w| w == b" obj")
            .unwrap_or(p.saturating_sub(400));
        let to = find(p, b"endobj").unwrap_or(bytes.len());
        let part = &bytes[from..to];
        let Some(c) = part.windows(6).position(|w| w == b"/Count") else {
            continue;
        };
        let n: String = part[c + 6..]
            .trim_ascii_start()
            .iter()
            .take_while(|b| b.is_ascii_digit())
            .map(|b| *b as char)
            .collect();
        most = most.max(n.parse::<u32>().ok());
    }
    most.filter(|n| *n > 0)
}

/// "i2c_tmp102.c wasn't sent. Check your connection and attach it again. Error F-500".
pub fn not_sent(lang: Lang, name: &str, code: &str) -> String {
    let mut a = FluentArgs::new();
    a.set("name", name.to_string());
    a.set("code", code.to_string());
    t(lang, "sf-not-sent", Some(&a))
}

#[component]
pub fn SessionContent(form: ContentForm, can_edit: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let files = use_context::<SessionFiles>();
    view! {
        <RichText label=Signal::derive(move || t(ui.lang.get(), "notify-text", None)) value=form.body
            disabled=Signal::stored(!can_edit) files=files.map(|f| f.text) start=form.start.get_value() />
        <AttachFiles form=form can_edit=can_edit attach=files.map(|f| f.attach) />
    }
}

/// The files and links attached, and the way to attach another: a session's, a task's or a
/// team's job's (P3.04, P3.06).
#[component]
pub fn AttachFiles(
    form: ContentForm,
    can_edit: bool,
    /// Sends one: the row it has in the form, and the file.
    attach: Option<Callback<(u32, web_sys::File)>>,
    /// What its button says; "Attach a file or a GitHub link" when it isn't given.
    #[prop(optional)]
    button: Option<&'static str>,
    /// Opens it from elsewhere on the page: on its two choices, or on the link (`true`).
    #[prop(optional)]
    asked: Option<RwSignal<Option<bool>>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<html::Input>::new();
    let open = RwSignal::new(false);
    let link_step = RwSignal::new(false);
    let link = RwSignal::new(String::new());
    let link_wrong = RwSignal::new(false);
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // The same file can be chosen again.
        i.set_value("");
        let (Some(f), Some(to)) = (file, attach) else {
            return;
        };
        open.set(false);
        form.failed.set(None);
        // The row of one that didn't go is over.
        form.files
            .update(|v| v.retain(|r| r.going != Going::NotSent));
        let (name, size) = (f.name(), f.size() as u64);
        if let Some(limit) = form.limits.get_untracked().of(&f.type_(), false)
            && size > limit
        {
            let lang = ui.lang.get_untracked();
            form.failed.set(Some(too_big(lang, &name, size, limit)));
            return;
        }
        let of = Attached {
            name: Some(name),
            size: Some(size),
            mime: Some(f.type_()),
            ..Attached::default()
        };
        to.run((form.add(of, Going::Sending(0)), f));
    };
    let add_link = Callback::new(move |_| {
        let to = link_for(&link.get_untracked())
            .filter(|l| l.starts_with("http") && is_safe_link(l) && l.len() <= 2000);
        let Some(to) = to else {
            return link_wrong.set(true);
        };
        let of = Attached {
            name: Some(link_name(&to)),
            link: Some(to),
            ..Attached::default()
        };
        form.add(of, Going::There);
        open.set(false);
    });
    Effect::new(move |_| {
        link.track();
        link_wrong.set(false);
    });
    let rows = move || {
        let lang = ui.lang.get();
        let all = form.files.get();
        (!all.is_empty()).then(|| {
            let rows = all
                .into_iter()
                .map(|r| {
                    let name = r.of.name.clone().or(r.of.link.clone()).unwrap_or_default();
                    let line = match r.going {
                        Going::There => caption(lang, &r.of),
                        Going::Sending(n) => sending(lang, n),
                        Going::NotSent => t(lang, "sf-row-not-sent", None),
                    };
                    let mut a = FluentArgs::new();
                    a.set("name", name.clone());
                    let take_off = t(lang, "sf-take-off", Some(&a));
                    let key = r.key;
                    let hub = is_github(&r.of);
                    view! {
                        <div class="row ws-file">
                            {hub.then(|| view! { <span class="row-lead ls-hub"><IconView icon=Icon::GitHub size=20 /></span> })}
                            <span class="row-text">
                                <span class="row-title t-body" dir="auto">{name}</span>
                                {(!line.is_empty()).then(|| view! { <span class="row-caption t-label-regular">{line}</span> })}
                            </span>
                            {can_edit.then(|| view! {
                                <IconButton icon=Icon::Close label=take_off
                                    on_click=Callback::new(move |_| {
                                        form.files.update(|v| v.retain(|r| r.key != key));
                                        if r.going == Going::NotSent {
                                            form.failed.set(None);
                                        }
                                    }) />
                            })}
                        </div>
                    }
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        })
    };
    Effect::new(move |_| {
        if let Some(asked) = asked
            && let Some(on_link) = asked.get()
        {
            asked.set(None);
            link.set(String::new());
            link_step.set(on_link);
            open.set(true);
        }
    });
    let full = move || form.files.with(|v| v.len() >= 50);
    view! {
        {rows}
        {move || form.failed.get().map(|m| view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{m}</span>
            </p>
        })}
        {can_edit.then(|| view! {
            <input type="file" hidden node_ref=input on:change=on_pick />
            <div class="ws-split">
                <Button label=tr(button.unwrap_or("sf-attach")) kind=ButtonKind::Secondary disabled=Signal::derive(full)
                    on_click=Callback::new(move |_| {
                        link_step.set(false);
                        link.set(String::new());
                        open.set(true);
                    }) />
            </div>
            <Sheet open=open title=tr("sf-attach") form=true>
                {move || if link_step.get() {
                    view! {
                        <TextField label=tr("own-link") value=link inputmode="url" autocomplete="off"
                            error=Signal::derive(move || link_wrong.get().then(|| t(ui.lang.get(), "rt-link-wrong", None))) />
                        <Button label=tr("rt-add") on_click=add_link />
                    }.into_any()
                } else {
                    view! {
                        <ListCard>
                            <ListRow title=Signal::derive(move || t(ui.lang.get(), if pc.get() { "rt-from-pc" } else { "rt-from-phone" }, None))
                                end=RowEnd::Chevron
                                on_click=Callback::new(move |_| if let Some(i) = input.get_untracked() { i.click() }) />
                            <ListRow title=tr("rt-from-link") end=RowEnd::Chevron
                                on_click=Callback::new(move |_| link_step.set(true)) />
                        </ListCard>
                    }.into_any()
                }}
            </Sheet>
        })}
    }
}

/// `#wse-*`: Figma's third session, its text and two files, and the states drawn on 26 Dec.
#[cfg(debug_assertions)]
pub fn sample(form: &ContentForm, state: &str) {
    let lang = expect_context::<Ui>().lang.get_untracked();
    form.limits.set(Limits {
        pictures: Some(10_000_000),
        videos: Some(100_000_000),
    });
    provide_context(SessionFiles {
        text: crate::debug::rich_text::files(),
        attach: Callback::new(|_| ()),
    });
    let file = |name: &str, pages: Option<u32>, size: u64| Attached {
        file: Some(name.into()),
        name: Some(name.into()),
        pages,
        size: Some(size),
        ..Attached::default()
    };
    if state == "text" {
        form.fill(None, None);
        return;
    }
    form.fill(
        Some(crate::debug::rich_text::i2c(lang, state == "bold")),
        Some(vec![
            file("slides.pdf", Some(31), 4_200_000),
            file("starter-code.zip", None, 2_100_000),
        ]),
    );
    let c = file("i2c_tmp102.c", None, 4_000);
    match state {
        "bold" => form.start.set_value(Some("bold")),
        "link" => form.start.set_value(Some("link")),
        "sending" => {
            form.add(c, Going::Sending(40));
        }
        "notsent" => {
            form.add(c, Going::NotSent);
            form.failed
                .set(Some(not_sent(lang, "i2c_tmp102.c", "F-500")));
        }
        "toobig" => form.failed.set(Some(too_big(
            lang,
            "recording.mov",
            640_000_000,
            100_000_000,
        ))),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pdf_says_its_pages() {
        let pdf = b"%PDF-1.4\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Kids [3 0 R] /Count 31 >> endobj\n\
            3 0 obj << /Type /Pages /Parent 2 0 R /Count 12 >> endobj\n\
            4 0 obj << /Type /Outlines /Count 99 >> endobj";
        assert_eq!(pdf_pages(pdf), Some(31));
        assert_eq!(pdf_pages(b"%PDF-1.7 packed"), None);
    }

    #[test]
    fn links_are_called_by_what_they_are() {
        assert_eq!(
            link_name("https://github.com/wameedh/embedded-systems/tree/main"),
            "wameedh/embedded-systems"
        );
        assert_eq!(
            link_name("https://www.ti.com/lit/tmp102.pdf"),
            "ti.com/lit/tmp102.pdf"
        );
    }
}
