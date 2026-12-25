//! P0.46 Send a notification (R71, R93). PC (243:114666): the title 40/48 in, then a
//! 560 form, 12 apart: To (a list row), Note or Warning, Title, Text (formatted: bold,
//! italic, underline, link), Also by email (a switch row), then Cancel and Send to 12.
//! Phone (243:114342): the same in one column 16 in, Send in a bar at the bottom.
//! States: no title (243:114397, the field's error), sending (243:114461, the button's
//! spinner), sent (243:114519, a success line above To, the text kept), not sent
//! (243:114578, an error line, the text kept). The note as it arrives: 243:114639.
//!
//! The text is kept as pieces (wameedh_supa::notify::Piece), never as HTML: the editor
//! is read back into pieces, and pieces are drawn as nodes, so nothing typed or pasted
//! becomes markup. Pasting keeps the words only.

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::notify::{Draft, Piece};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyState {
    Editing,
    Sending,
    /// In the Inbox of `n` people; with "Also by email", the emails went too.
    Sent {
        n: u32,
        emailed: bool,
    },
    /// Nothing was sent; the text is kept.
    NotSent(String),
    /// In the Inbox of `n` people, but the emails didn't go.
    EmailNotSent {
        n: u32,
        code: String,
    },
}

/// Merges neighbours with the same marks, and drops empty pieces.
pub fn tidy(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces.into_iter().filter(|p| !p.t.is_empty()) {
        match out.last_mut() {
            Some(last)
                if last.b == p.b && last.i == p.i && last.u == p.u && last.href == p.href =>
            {
                last.t.push_str(&p.t)
            }
            _ => out.push(p),
        }
    }
    // No blank lines at the end.
    while let Some(last) = out.last_mut() {
        let trimmed = last.t.trim_end_matches(['\n', ' ']).len();
        if trimmed == 0 {
            out.pop();
        } else {
            last.t.truncate(trimmed);
            break;
        }
    }
    out
}

/// A link the text may carry: what was selected, when it reads as an address.
pub fn link_for(selected: &str) -> Option<String> {
    let s = selected.trim();
    if s.is_empty() || s.contains(char::is_whitespace) {
        return None;
    }
    if s.starts_with("https://") || s.starts_with("http://") || s.starts_with("mailto:") {
        return Some(s.to_string());
    }
    if s.contains('@') && !s.contains('/') {
        return Some(format!("mailto:{s}"));
    }
    let host = s.split('/').next().unwrap_or_default();
    (host.contains('.') && !host.starts_with('.') && !host.ends_with('.'))
        .then(|| format!("https://{s}"))
}

/// Reads the editor's nodes into pieces.
fn read_nodes(node: &web_sys::Node, mark: &Piece, out: &mut Vec<Piece>) {
    let children = node.child_nodes();
    for k in 0..children.length() {
        let Some(c) = children.item(k) else { continue };
        match c.node_type() {
            web_sys::Node::TEXT_NODE => out.push(Piece {
                t: c.text_content().unwrap_or_default().replace('\u{a0}', " "),
                ..mark.clone()
            }),
            web_sys::Node::ELEMENT_NODE => {
                let tag = c.node_name().to_ascii_lowercase();
                let mut m = mark.clone();
                match tag.as_str() {
                    "br" => {
                        out.push(Piece {
                            t: "\n".into(),
                            ..Piece::default()
                        });
                        continue;
                    }
                    "b" | "strong" => m.b = true,
                    "i" | "em" => m.i = true,
                    "u" => m.u = true,
                    "a" => {
                        m.href = c
                            .dyn_ref::<web_sys::Element>()
                            .and_then(|e| e.get_attribute("href"))
                            .and_then(|h| link_for(&h))
                    }
                    _ => {}
                }
                // Enter makes a new block (div or p): a line break before it.
                if matches!(tag.as_str(), "div" | "p") && !out.is_empty() {
                    out.push(Piece {
                        t: "\n".into(),
                        ..Piece::default()
                    });
                }
                read_nodes(&c, &m, out);
            }
            _ => {}
        }
    }
}

/// Draws pieces as nodes (for the editor's first text).
fn fill(el: &web_sys::HtmlElement, pieces: &[Piece]) {
    let doc = document();
    el.set_text_content(None);
    for p in pieces {
        for (n, line) in p.t.split('\n').enumerate() {
            if n > 0
                && let Ok(br) = doc.create_element("br")
            {
                let _ = el.append_child(&br);
            }
            if line.is_empty() {
                continue;
            }
            let mut node: web_sys::Node = doc.create_text_node(line).into();
            for (on, tag) in [(p.u, "u"), (p.i, "i"), (p.b, "b")] {
                if on && let Ok(w) = doc.create_element(tag) {
                    let _ = w.append_child(&node);
                    node = w.into();
                }
            }
            if let Some(href) = &p.href
                && let Ok(a) = doc.create_element("a")
            {
                let _ = a.set_attribute("href", href);
                let _ = a.append_child(&node);
                node = a.into();
            }
            let _ = el.append_child(&node);
        }
    }
}

/// Draws pieces for reading: the note as it arrives.
#[component]
pub fn Pieces(pieces: Vec<Piece>) -> impl IntoView {
    pieces
        .into_iter()
        .map(|p| {
            let lines = p.t.split('\n').map(str::to_string).collect::<Vec<_>>();
            let text = lines
                .into_iter()
                .enumerate()
                .map(|(n, l)| view! { {(n > 0).then(|| view! { <br /> })}{l} })
                .collect_view();
            let inner = view! {
                <span class:rt-b=p.b class:rt-i=p.i class:rt-u=p.u>{text}</span>
            };
            match p.href {
                Some(h) => {
                    view! { <a href=h target="_blank" rel="noopener noreferrer">{inner}</a> }
                        .into_any()
                }
                None => inner.into_any(),
            }
        })
        .collect_view()
}

#[component]
pub fn SendNotification(
    /// Under "To": "Amina Belkacem", or "12 people: missed 3 or more sessions of ...".
    #[prop(into)]
    to: Signal<String>,
    /// How many people it goes to.
    #[prop(into)]
    count: Signal<u32>,
    /// How many of them have no notifications on a device; none while it isn't known.
    #[prop(optional, into)]
    without: Signal<Option<u32>>,
    #[prop(into)] state: Signal<NotifyState>,
    phone: bool,
    on_send: Callback<Draft>,
    on_back: Callback<()>,
    /// Changes who it goes to (a selection); without it, To doesn't open.
    #[prop(optional)]
    on_to: Option<Callback<()>>,
    /// What the form starts with (the debug pages).
    #[prop(optional)]
    initial: Option<Draft>,
    /// Shows the title's error at once (the "no title" debug page).
    #[prop(optional)]
    title_error_now: bool,
    /// From the Person page on PC (P0.31, 242:112870): a dialog over the page, titled
    /// "Send Amina Belkacem a notification", with Kind, Title and Text only.
    #[prop(optional)]
    dialog: Option<RwSignal<bool>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let start = initial.unwrap_or_else(|| Draft {
        tone: "note".into(),
        ..Draft::default()
    });
    let tone = RwSignal::new(start.tone.clone());
    let title = RwSignal::new(start.title.clone());
    let by_email = RwSignal::new(start.by_email);
    let tried = RwSignal::new(title_error_now);
    let editor = NodeRef::<html::Div>::new();
    let first_body = StoredValue::new(start.body.clone());
    Effect::new(move |_| {
        if let Some(el) = editor.get() {
            fill(&el, &first_body.get_value());
        }
    });
    let title_error = Signal::derive(move || {
        (tried.get() && title.with(|v| v.trim().is_empty()))
            .then(|| t(ui.lang.get(), "notify-title-missing", None))
    });
    let busy = Signal::derive(move || state.get() == NotifyState::Sending);

    let send = Callback::new(move |_| {
        tried.set(true);
        if title.with_untracked(|v| v.trim().is_empty()) || busy.get_untracked() {
            return;
        }
        let mut body = Vec::new();
        if let Some(el) = editor.get_untracked() {
            read_nodes(&el, &Piece::default(), &mut body);
        }
        on_send.run(Draft {
            tone: tone.get_untracked(),
            title: title.get_untracked().trim().to_string(),
            body: tidy(body),
            by_email: by_email.get_untracked(),
        });
    });

    let html_doc = move || document().dyn_into::<web_sys::HtmlDocument>().ok();
    let command = move |cmd: &'static str| {
        move |ev: web_sys::MouseEvent| {
            // Keep the selection in the text.
            ev.prevent_default();
            if let Some(d) = html_doc() {
                let _ = d.exec_command(cmd);
            }
        }
    };
    let link = move |ev: web_sys::MouseEvent| {
        ev.prevent_default();
        let selected = window()
            .get_selection()
            .ok()
            .flatten()
            .and_then(|s| s.to_string().as_string())
            .unwrap_or_default();
        if let (Some(url), Some(d)) = (link_for(&selected), html_doc()) {
            let _ = d.exec_command_with_show_ui_and_value("createLink", false, &url);
        }
    };
    let paste = move |ev: web_sys::ClipboardEvent| {
        ev.prevent_default();
        let text = ev
            .clipboard_data()
            .and_then(|c| c.get_data("text/plain").ok())
            .unwrap_or_default();
        if let Some(d) = html_doc() {
            let _ = d.exec_command_with_show_ui_and_value("insertText", false, &text);
        }
    };

    let message = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        let (ok, text) = match state.get() {
            NotifyState::Sent { n, emailed } => {
                a.set("n", n);
                let key = if emailed {
                    "notify-sent-email"
                } else if without.get().is_some_and(|w| w < n) {
                    "notify-sent-push"
                } else {
                    "notify-sent"
                };
                (true, t(lang, key, Some(&a)))
            }
            NotifyState::NotSent(code) => {
                a.set("code", code);
                (false, t(lang, "notify-not-sent", Some(&a)))
            }
            NotifyState::EmailNotSent { n, code } => {
                a.set("n", n);
                a.set("code", code);
                (false, t(lang, "notify-email-not-sent", Some(&a)))
            }
            _ => return None,
        };
        Some(view! {
            <p class="form-message t-label-regular" class:form-message-success=ok
                class:form-message-error=!ok role=if ok { "status" } else { "alert" }>
                <IconView icon=if ok { Icon::Check } else { Icon::Alert } size=18 />
                <span>{text}</span>
            </p>
        })
    };
    let send_label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", count.get());
        t(ui.lang.get(), "notify-send", Some(&a))
    });
    let email_caption = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", without.get().unwrap_or(count.get()));
        t(ui.lang.get(), "notify-email-caption", Some(&a))
    });
    let tone_button = move |value: &'static str, key: &'static str| {
        let chosen = move || tone.with(|v| v == value);
        view! {
            <button type="button" role="radio" class="choice-option notify-tone t-label"
                class:choice-chosen=chosen
                aria-checked=move || if chosen() { "true" } else { "false" }
                on:click=move |_| tone.set(value.into())>
                {tr(key)}
            </button>
        }
    };
    let send_button = move || {
        view! {
            <Button label=send_label busy=busy on_click=send />
        }
    };

    if let Some(open) = dialog {
        let dialog_title = Signal::derive(move || {
            let mut a = FluentArgs::new();
            a.set("name", to.get());
            t(ui.lang.get(), "notify-dialog-title", Some(&a))
        });
        // Only a failure shows here; once sent, the dialog closes onto the page's line.
        let failed = move || {
            matches!(
                state.get(),
                NotifyState::NotSent(_) | NotifyState::EmailNotSent { .. }
            )
            .then(message)
        };
        return view! {
            <Sheet open=open title=dialog_title form=true wide=true
                actions=Box::new(move || view! {
                    <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=on_back />
                    {send_button()}
                }.into_any())>
                {failed}
                <div class="notify-tones" role="radiogroup" aria-label=tr("notify-kind")>
                    {tone_button("note", "notify-note")}
                    {tone_button("warning", "notify-warning")}
                </div>
                <TextField label=tr("notify-title-field") value=title error=title_error />
                <div class="field">
                    <span class="field-label t-label notify-text-label" id="notify-text-label">{tr("notify-text")}</span>
                    <div class="rt-box">
                        <div class="rt-tools" role="toolbar" aria-label=tr("notify-text")>
                            <button type="button" class="rt-tool rt-b" aria-label=tr("notify-bold") on:mousedown=command("bold")>"B"</button>
                            <button type="button" class="rt-tool rt-i" aria-label=tr("notify-italic") on:mousedown=command("italic")>"I"</button>
                            <button type="button" class="rt-tool rt-u" aria-label=tr("notify-underline") on:mousedown=command("underline")>"U"</button>
                            <button type="button" class="rt-tool rt-link" aria-label=tr("notify-link") on:mousedown=link>
                                <IconView icon=Icon::Link size=18 />
                            </button>
                        </div>
                        <div class="rt-text t-body" contenteditable="true" role="textbox" aria-multiline="true"
                            aria-labelledby="notify-text-label" node_ref=editor on:paste=paste></div>
                    </div>
                </div>
            </Sheet>
        }
        .into_any();
    }

    view! {
        <div class="notify" class:notify-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h1 class="t-large-title notify-title">{tr("notify-title")}</h1>
            <div class="notify-form">
                {message}
                <ListCard>
                    {match on_to {
                        Some(cb) => view! { <ListRow title=tr("notify-to") caption=to end=RowEnd::Chevron on_click=cb /> }.into_any(),
                        None => view! { <ListRow title=tr("notify-to") caption=to end=RowEnd::Nothing /> }.into_any(),
                    }}
                </ListCard>
                <div class="notify-tones" role="radiogroup" aria-label=tr("notify-kind")>
                    {tone_button("note", "notify-note")}
                    {tone_button("warning", "notify-warning")}
                </div>
                <TextField label=tr("notify-title-field") value=title error=title_error />
                <div class="field">
                    <span class="field-label t-label notify-text-label" id="notify-text-label">{tr("notify-text")}</span>
                    <div class="rt-box">
                        <div class="rt-tools" role="toolbar" aria-label=tr("notify-text")>
                            <button type="button" class="rt-tool rt-b" aria-label=tr("notify-bold") on:mousedown=command("bold")>"B"</button>
                            <button type="button" class="rt-tool rt-i" aria-label=tr("notify-italic") on:mousedown=command("italic")>"I"</button>
                            <button type="button" class="rt-tool rt-u" aria-label=tr("notify-underline") on:mousedown=command("underline")>"U"</button>
                            <button type="button" class="rt-tool rt-link" aria-label=tr("notify-link") on:mousedown=link>
                                <IconView icon=Icon::Link size=18 />
                            </button>
                        </div>
                        <div class="rt-text t-body" contenteditable="true" role="textbox" aria-multiline="true"
                            aria-labelledby="notify-text-label" node_ref=editor on:paste=paste></div>
                    </div>
                </div>
                <ListCard>
                    <ListRow title=tr("notify-email") caption=email_caption end=RowEnd::Switch(by_email) />
                </ListCard>
                {(!phone).then(|| view! {
                    <div class="notify-actions">
                        <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=on_back />
                        {send_button()}
                    </div>
                })}
            </div>
            {phone.then(|| view! { <div class="fonts-bar notify-bar">{send_button()}</div> })}
        </div>
    }
    .into_any()
}

/// P0.46 (243:114639): the note as it arrives, opened from the Inbox.
#[component]
pub fn NoteView(
    warning: bool,
    from: String,
    title: String,
    body: Vec<Piece>,
    /// "Tue 8 Dec, 11:20".
    at: String,
    /// `from` is the whole line: not someone's message ("From Nour Hamidi", or nothing).
    #[prop(optional)]
    told: bool,
    /// The way to what it is about (P2.14).
    #[prop(optional_no_strip)]
    opens: Option<(String, Callback<()>)>,
    #[prop(optional)] on_back: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let has_from = !from.is_empty();
    let line = Signal::derive(move || {
        if told {
            return from.clone();
        }
        let mut a = FluentArgs::new();
        a.set("name", from.clone());
        t(
            ui.lang.get(),
            if warning {
                "note-from-warning"
            } else {
                "note-from"
            },
            Some(&a),
        )
    });
    view! {
        <article class="note-view">
            {on_back.map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            {has_from.then(|| view! {
                <p class="note-from t-label-regular">
                    <IconView icon=if warning { Icon::Alert } else { Icon::Inbox } size=18 />
                    <span>{line}</span>
                </p>
            })}
            <h1 class="t-large-title note-title">{title}</h1>
            {(!body.is_empty()).then(|| view! { <p class="t-body note-body"><Pieces pieces=body /></p> })}
            <p class="t-caption note-at">{at}</p>
            {opens.map(|(label, go)| view! {
                <div class="note-opens"><Button label=label on_click=go /></div>
            })}
        </article>
    }
}

/// Debug page `#notify-{full,notitle,sending,sent,notsent,received}`, Figma's twelve
/// people who missed three sessions.
#[cfg(debug_assertions)]
#[component]
pub fn NotifyPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let (title, body, to) = match lang {
        Lang::Ar => (
            "غبت عن 3 حصص من الأنظمة المدمجة",
            vec![
                Piece { t: "غبت عن 3 حصص دون تبرير. ".into(), ..Piece::default() },
                Piece { t: "غياب آخر".into(), b: true, ..Piece::default() },
                Piece { t: " ولن تكون الشهادة ممكنة. أخبر مرشدك إن كان هناك أمر ما.".into(), ..Piece::default() },
            ],
            "12 شخصًا: غابوا عن 3 حصص أو أكثر من الأنظمة المدمجة",
        ),
        _ => (
            "You missed 3 sessions of Embedded Systems",
            vec![
                Piece { t: "You missed 3 sessions with no justification. ".into(), ..Piece::default() },
                Piece { t: "One more".into(), b: true, ..Piece::default() },
                Piece { t: " and the certificate isn\u{2019}t possible. Tell your mentor if something is wrong.".into(), ..Piece::default() },
            ],
            "12 people: missed 3 or more sessions of Embedded Systems",
        ),
    };
    if state == "received" {
        return view! {
            <div class="edit-phone">
                <NoteView warning=true from="Nour Hamidi".into() title=title.into() body=body
                    at=Day::parse("2026-12-08").map(|d| format!("{}, 11:20", d.short_with_weekday(lang))).unwrap_or_default()
                    on_back=Callback::new(|_| ()) />
            </div>
        }
        .into_any();
    }
    let draft = Draft {
        tone: "warning".into(),
        title: if state == "notitle" {
            String::new()
        } else {
            title.into()
        },
        body,
        by_email: true,
    };
    let st = match state.as_str() {
        "sending" => NotifyState::Sending,
        "sent" => NotifyState::Sent {
            n: 12,
            emailed: false,
        },
        "notsent" => NotifyState::NotSent("N-500".into()),
        _ => NotifyState::Editing,
    };
    let st = StoredValue::new(st);
    let draft = StoredValue::new(draft);
    let notitle = state == "notitle";
    let screen = move |phone: bool| {
        view! {
            <SendNotification to=to.to_string() count=12u32 state=Signal::stored(st.get_value()) phone=phone
                on_send=Callback::new(|_| ()) on_back=Callback::new(|_| ()) on_to=Callback::new(|_| ())
                initial=draft.get_value() title_error_now=notitle />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidies_pieces() {
        let p = |t: &str, b: bool| Piece {
            t: t.into(),
            b,
            ..Piece::default()
        };
        assert_eq!(
            tidy(vec![
                p("You ", false),
                p("missed", false),
                p("", true),
                p("One", true),
                p("\n\n", false)
            ]),
            vec![p("You missed", false), p("One", true)]
        );
    }

    #[test]
    fn links_only_addresses() {
        assert_eq!(
            link_for("wameedh.tech"),
            Some("https://wameedh.tech".into())
        );
        assert_eq!(
            link_for("wameedh.sc@gmail.com"),
            Some("mailto:wameedh.sc@gmail.com".into())
        );
        assert_eq!(link_for("https://x.dz/a"), Some("https://x.dz/a".into()));
        assert_eq!(link_for("javascript:alert(1)"), None);
        assert_eq!(link_for("one more"), None);
    }
}
