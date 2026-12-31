//! Files on their way to the club's Drive for a ticket (P7.02's part 288:34611, P7.03's reply
//! 279:32250): each says its name and size, how far it is, and why one wasn't taken.

use std::collections::HashMap;

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, stopped};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::Sent;
use crate::screens::contacts::{comma, whole};
use crate::screens::ticket_words::args;

pub const LIMIT_MB: u32 = 25;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct One {
    key: u32,
    pub name: RwSignal<String>,
    pub sent: RwSignal<Sent>,
}

#[derive(Clone, Copy)]
pub struct Files {
    pub list: RwSignal<Vec<One>>,
    /// Too big to be added: its name and bytes.
    pub refused: RwSignal<Option<(String, f64)>>,
    /// Sent and then taken off: for the trash.
    pub loose: RwSignal<Vec<String>>,
    /// Kept to send them again.
    files: StoredValue<HashMap<u32, web_sys::File>, LocalStorage>,
    next: StoredValue<u32>,
    owner: StoredValue<Option<Owner>>,
}

pub type SendFile = Callback<(Files, One, web_sys::File)>;

impl Files {
    pub fn new() -> Self {
        Self {
            list: RwSignal::new(Vec::new()),
            refused: RwSignal::new(None),
            loose: RwSignal::new(Vec::new()),
            files: StoredValue::new_local(HashMap::new()),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    pub fn push(&self, name: &str, sent: Sent) -> One {
        self.next.update_value(|n| *n += 1);
        let key = self.next.get_value();
        let make = || One {
            key,
            name: RwSignal::new(name.into()),
            sent: RwSignal::new(sent),
        };
        let one = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.list.update(|l| l.push(one));
        one
    }

    pub fn add(&self, f: web_sys::File, send: SendFile) {
        self.refused.set(None);
        if f.size() > f64::from(LIMIT_MB) * 1_000_000.0 {
            self.refused.set(Some((f.name(), f.size())));
            return;
        }
        let one = self.push(
            &f.name(),
            Sent {
                size: f.size() as u64,
                going: Some(0),
                ..Sent::default()
            },
        );
        self.files.update_value(|m| {
            m.insert(one.key, f.clone());
        });
        send.run((*self, one, f));
    }

    /// One file: the new one takes the place of the one before, once it isn't refused.
    pub fn only(&self, f: web_sys::File, send: SendFile) {
        self.add(f, send);
        if self.refused.with_untracked(Option::is_none) {
            let before: Vec<_> = self
                .list
                .with_untracked(|l| l[..l.len().saturating_sub(1)].to_vec());
            before.into_iter().for_each(|o| self.remove(o));
        }
    }

    pub fn again(&self, one: One, send: SendFile) {
        if let Some(f) = self.files.with_value(|m| m.get(&one.key).cloned()) {
            one.sent.update(|s| {
                s.failed = None;
                s.going = Some(0);
            });
            send.run((*self, one, f));
        }
    }

    pub fn remove(&self, one: One) {
        if let Some(id) = one.sent.with_untracked(|s| s.id.clone()) {
            self.loose.update(|l| l.push(id));
        }
        self.files.update_value(|m| {
            m.remove(&one.key);
        });
        self.list.update(|l| l.retain(|x| x.key != one.key));
    }

    /// Everything goes; `used` when they are in a ticket now.
    pub fn empty(&self, used: bool) {
        if !used {
            let ids = self.ids();
            if !ids.is_empty() {
                self.loose.update(|l| l.extend(ids));
            }
        }
        self.list.set(Vec::new());
        self.refused.set(None);
        self.files.update_value(HashMap::clear);
    }

    pub fn has(&self, one: One) -> bool {
        self.list
            .try_with_untracked(|l| l.iter().any(|x| x.key == one.key))
            .unwrap_or(false)
    }

    pub fn ids(&self) -> Vec<String> {
        self.list
            .get_untracked()
            .iter()
            .filter_map(|o| o.sent.with_untracked(|s| s.id.clone()))
            .collect()
    }

    pub fn going(&self) -> bool {
        self.list
            .with(|l| l.iter().any(|o| o.sent.with(|s| s.going.is_some())))
    }

    pub fn failed(&self) -> bool {
        self.list
            .with(|l| l.iter().any(|o| o.sent.with(|s| s.failed.is_some())))
    }
}

/// "180 KB", "2.4 MB".
pub fn size(lang: Lang, bytes: u64) -> String {
    let (key, n) = if bytes < 1_000_000 {
        ("tkt-kb", format!("{}", bytes.div_ceil(1000).max(1)))
    } else {
        let mb = bytes as f64 / 1_000_000.0;
        let said = if mb < 10.0 {
            format!("{mb:.1}").trim_end_matches(".0").to_string()
        } else {
            format!("{}", mb.round() as u64)
        };
        let said = if lang == Lang::Fr {
            said.replace('.', ",")
        } else {
            said
        };
        ("tkt-mb", said)
    };
    whole(&t(lang, key, Some(&args([("n", n.into())]))))
}

/// That one is too big, or not there yet.
#[component]
pub fn FileNote(files: Files, on_send: SendFile) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    move || {
        let lang = ui.lang.get();
        let line = |text: String, retry: Option<One>| {
            view! {
                <div class="form-message form-message-error t-label-regular of-note" class:of-note-retry=retry.is_some() role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{text}</span>
                    {retry.map(|one| view! {
                        <Button label=tr("up-retry") kind=ButtonKind::Quiet
                            on_click=Callback::new(move |_| files.again(one, on_send)) />
                    })}
                </div>
            }
        };
        if let Some((name, bytes)) = files.refused.get() {
            let a = args([
                ("name", name.into()),
                ("size", ((bytes / 1_000_000.0).ceil() as u32).into()),
                ("n", LIMIT_MB.into()),
            ]);
            return Some(line(whole(&t(lang, "tkt-too-big", Some(&a))), None));
        }
        let bad = files
            .list
            .get()
            .into_iter()
            .find_map(|o| o.sent.with(|s| s.failed.clone()).map(|c| (o, c)));
        bad.map(|(one, code)| {
            let text = if code == "F-500" {
                stopped(lang)
            } else {
                t(
                    lang,
                    "of-not-sent",
                    Some(&args([("code", whole(&code).into())])),
                )
            };
            line(text, Some(one))
        })
    }
}

/// "podium-12.jpg, 2.1 MB" with Remove.
#[component]
pub fn FileRows(files: Files) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let one = move |o: One| {
        let said = move || {
            let lang = ui.lang.get();
            let end = o.sent.with(|s| match s.going {
                Some(p) => t(lang, "up-uploading", Some(&args([("p", p.into())]))),
                None => size(lang, s.size),
            });
            view! { <bdi>{o.name.get()}</bdi>{comma(lang)}{end} }
        };
        view! {
            <li class="tkt-file">
                <span class="t-body tkt-file-name">{said}</span>
                <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |_| files.remove(o)) />
            </li>
        }
    };
    let any = Memo::new(move |_| files.list.with(|l| !l.is_empty()));
    view! {
        <Show when=move || any.get()>
            <ul class="tkt-files"><For each=move || files.list.get() key=|o| o.key let:o>{one(o)}</For></ul>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        let s = |l, n| {
            size(l, n)
                .replace(['\u{2068}', '\u{2069}', '\u{a0}', '\u{202f}'], " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
        };
        assert_eq!(s(Lang::En, 180_000), "180 KB");
        assert_eq!(s(Lang::En, 2_140_000), "2.1 MB");
        assert_eq!(s(Lang::Fr, 2_140_000), "2,1 Mo");
        assert_eq!(s(Lang::En, 84_000_000), "84 MB");
    }
}
