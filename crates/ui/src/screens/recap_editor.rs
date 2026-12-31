//! P8.11 A template's screens and P8.09 one person's: the screens in order, the one picked as
//! the person sees it, and what is on it. The same editor; a person's says less, since their
//! pictures and words are already there.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::recap::{Layer, Recap, Screen, Shot, Template};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd,
    Select, SelectOption, Sheet, SkeletonRow, TextArea,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificates_confirm::with;
use crate::screens::logistics_words::of;
use crate::screens::recap::RecapPage;
use crate::screens::recap_admin::{template_name, whom};
use crate::screens::recap_story::{Story, StoryActs, StoryPictures};
use crate::screens::recap_words::{
    Part, STATS, said, say_blank, screen_name, screens, shots, steps,
};
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::ticket_words::first_name;
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::{Load, load_error};

/// Twelve pictures at most on one screen, thirty screens, twelve layers (the database says so).
const PICTURES: usize = 12;
const SCREENS: usize = 30;
const LAYERS: usize = 12;

#[derive(Debug, Clone, PartialEq)]
pub enum Whose {
    Template(Template),
    /// Their name, and the day theirs was sent.
    Person {
        id: String,
        name: String,
        posted: Option<String>,
    },
}

/// What was taken off a sheet of pictures, for Undo.
#[derive(Debug, Clone, PartialEq)]
pub struct Removed {
    pub screen: String,
    pub layer: String,
    pub was: Option<Vec<String>>,
    pub shot: Shot,
}

/// A background on its way.
#[derive(Debug, Clone, PartialEq)]
pub enum Sending {
    No,
    Going(u8),
    /// The file's name and the code.
    Failed(String, String),
}

#[derive(Clone, Copy)]
pub struct EditorLook {
    pub open: RwSignal<bool>,
    pub whose: RwSignal<Option<Whose>>,
    /// Whose facts and pictures fill it while it is edited.
    pub recap: RwSignal<Load<Recap>>,
    pub screens: RwSignal<Vec<Screen>>,
    pub was: RwSignal<Vec<Screen>>,
    pub at: RwSignal<String>,
    pub layer: RwSignal<Option<String>>,
    /// The green line: a screen was added after this one, or all is saved.
    pub added: RwSignal<Option<String>>,
    pub saved: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    pub tried: RwSignal<bool>,
    pub adding: RwSignal<bool>,
    pub adding_layer: RwSignal<bool>,
    /// The layer whose pictures are being chosen, and those ticked.
    pub choosing: RwSignal<Option<String>>,
    pub ticked: RwSignal<Vec<String>>,
    pub removed: RwSignal<Option<Removed>>,
    pub sending: RwSignal<Sending>,
    pub playing: RwSignal<bool>,
    pub step: RwSignal<usize>,
    pub resetting: RwSignal<bool>,
}

fn new_id(kind: char) -> String {
    let r = js_sys::Math::random() * 4_294_967_296.0;
    format!("{kind}{:x}-{:x}", r as u64, js_sys::Date::now() as u64)
}

impl EditorLook {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            whose: RwSignal::new(None),
            recap: RwSignal::new(Load::Loading),
            screens: RwSignal::new(Vec::new()),
            was: RwSignal::new(Vec::new()),
            at: RwSignal::new(String::new()),
            layer: RwSignal::new(None),
            added: RwSignal::new(None),
            saved: RwSignal::new(false),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            tried: RwSignal::new(false),
            adding: RwSignal::new(false),
            adding_layer: RwSignal::new(false),
            choosing: RwSignal::new(None),
            ticked: RwSignal::new(Vec::new()),
            removed: RwSignal::new(None),
            sending: RwSignal::new(Sending::No),
            playing: RwSignal::new(false),
            step: RwSignal::new(0),
            resetting: RwSignal::new(false),
        }
    }

    /// Opens on these screens, the first one picked.
    pub fn show(&self, whose: Whose, screens: Vec<Screen>) {
        self.at
            .set(screens.first().map(|s| s.id.clone()).unwrap_or_default());
        self.was.set(screens.clone());
        self.screens.set(screens);
        self.whose.set(Some(whose));
        self.layer.set(None);
        self.added.set(None);
        self.saved.set(false);
        self.failed.set(None);
        self.tried.set(false);
        self.adding.set(false);
        self.adding_layer.set(false);
        self.choosing.set(None);
        self.removed.set(None);
        self.sending.set(Sending::No);
        self.playing.set(false);
        self.resetting.set(false);
        self.open.set(true);
    }

    pub fn changed(&self) -> bool {
        self.screens.with(|a| self.was.with(|b| a != b))
    }

    /// Changes the screens; what was said of the last change goes.
    fn change(&self, f: impl FnOnce(&mut Vec<Screen>)) {
        self.added.set(None);
        self.saved.set(false);
        self.failed.set(None);
        self.screens.update(f);
    }

    pub fn change_screen(&self, id: &str, f: impl FnOnce(&mut Screen)) {
        self.change(|all| {
            if let Some(s) = all.iter_mut().find(|s| s.id == id) {
                f(s);
            }
        });
    }

    fn change_layer(&self, screen: &str, layer: &str, f: impl FnOnce(&mut Layer)) {
        self.change_screen(screen, |s| {
            if let Some(l) = s.layers.iter_mut().find(|l| l.id == layer) {
                f(l);
            }
        });
    }

    fn pick(&self, screen: &str) {
        self.at.set(screen.into());
        self.layer.set(None);
        self.removed.set(None);
        self.sending.set(Sending::No);
    }

    /// The first text left empty is shown; nothing is saved while there is one.
    pub fn complete(&self) -> bool {
        self.tried.set(true);
        let empty = self.screens.with_untracked(|all| first_empty(all));
        match empty {
            Some((s, l)) => {
                self.at.set(s);
                if matches!(self.whose.get_untracked(), Some(Whose::Template(_))) {
                    self.layer.set(Some(l));
                }
                false
            }
            None => self.screens.with_untracked(|a| !a.is_empty()),
        }
    }
}

impl Default for EditorLook {
    fn default() -> Self {
        Self::new()
    }
}

/// (screen, layer) of the first text with nothing written.
fn first_empty(all: &[Screen]) -> Option<(String, String)> {
    all.iter().find_map(|s| {
        let l = s.layers.iter().find(|l| {
            l.kind == "text"
                && l.text
                    .as_deref()
                    .map_or(l.say.is_none(), |x| x.trim().is_empty())
        })?;
        Some((s.id.clone(), l.id.clone()))
    })
}

/// What the page asks for; its section answers.
#[derive(Clone, Copy)]
pub struct EditorActs {
    pub save: Callback<()>,
    /// A background, for this screen.
    pub file: Callback<(String, web_sys::File)>,
    /// A person's: back to their template.
    pub reset: Callback<()>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

fn layer(kind: &str) -> Layer {
    Layer {
        id: new_id('l'),
        kind: kind.into(),
        ..Default::default()
    }
}

fn animated(kind: &str, anim: &str, starts: &str) -> Layer {
    Layer {
        anim: Some(anim.into()),
        starts: Some(starts.into()),
        delay: Some(0),
        ..layer(kind)
    }
}

fn words(say: Option<&str>, style: &str, colour: &str, starts: &str) -> Layer {
    Layer {
        say: say.map(Into::into),
        text: say.is_none().then(String::new),
        style: Some(style.into()),
        colour: Some(colour.into()),
        ..animated("text", "rise", starts)
    }
}

fn number(stat: &str, stars: bool) -> Layer {
    let anim = if stars { "stars" } else { "count" };
    Layer {
        stat: Some(stat.into()),
        shown: Some(if stars { "stars" } else { "number" }.into()),
        ..animated("number", anim, "trace")
    }
}

fn sheet(what: &str, count: u32) -> Layer {
    Layer {
        what: Some(what.into()),
        count: Some(count),
        ..animated("pictures", "rise", "after")
    }
}

/// A screen just added, with what its kind starts with.
fn fresh(kind: &str, person: bool) -> Screen {
    let layers = match (kind, person) {
        ("opening", _) => vec![
            words(Some("opening"), "display", "ink", "trace"),
            words(Some("opening-line"), "body", "copy", "after"),
        ],
        ("year", _) => vec![animated("moments", "rise", "trace")],
        ("numbers", _) => vec![number("evenings", false)],
        ("pictures", true) => vec![
            words(None, "title", "ink", "trace"),
            Layer {
                what: Some("chosen".into()),
                items: Some(Vec::new()),
                ..sheet("chosen", PICTURES as u32)
            },
        ],
        ("pictures", _) => vec![
            words(Some("pictures"), "title", "ink", "trace"),
            sheet("in", 6),
        ],
        ("picture", _) => vec![
            sheet("one", 1),
            words((!person).then_some("picture"), "heading", "ink", "after"),
        ],
        ("took", _) => vec![
            words(Some("took"), "title", "ink", "trace"),
            sheet("took", 3),
            words(Some("took-line"), "body", "copy", "after"),
        ],
        ("light", _) => vec![
            words(Some("thanks"), "display", "ink", "after"),
            words(Some("thanks-line"), "heading", "copy", "after"),
        ],
        _ => vec![words(None, "display", "ink", "trace")],
    };
    Screen {
        id: new_id('s'),
        kind: kind.into(),
        back: "trace".into(),
        layers,
        ..Default::default()
    }
}

/// Where a new screen goes: after the picked one, but before the light, which ends it.
fn gap(all: &[Screen], at: &str) -> usize {
    let i = all
        .iter()
        .position(|s| s.id == at)
        .map_or(all.len(), |i| i + 1);
    let end = match all.last() {
        Some(l) if l.kind == "light" => all.len() - 1,
        _ => all.len(),
    };
    i.min(end)
}

/// A template's new layer by its row, `None` for one it can't have twice.
fn fresh_layer(kind: &str) -> Layer {
    match kind {
        "text" => words(None, "title", "ink", "after"),
        "number" => number("evenings", false),
        "pictures" => sheet("in", 6),
        k => layer(k),
    }
}

/// The app's sentence with its blanks, or what was written instead.
fn written(lang: Lang, l: &Layer) -> String {
    match (&l.text, &l.say) {
        (Some(x), _) => x.clone(),
        (None, Some(k)) => say_blank(lang, k),
        _ => String::new(),
    }
}

/// What is typed over the app's sentence; the same words again are the app's, in every language.
fn write(lang: Lang, l: &mut Layer, text: String, was: Option<&str>) {
    match was {
        Some(k) if text == say_blank(lang, k) => {
            l.say = Some(k.into());
            l.text = None;
        }
        _ => {
            l.say = None;
            l.text = Some(text.chars().take(400).collect());
        }
    }
}

/// "Text" over what it says, in the list of layers.
fn layer_said(lang: Lang, l: &Layer) -> (String, Option<String>) {
    let name = t(lang, &format!("rce-l-{}", l.kind), None);
    let line = match l.kind.as_str() {
        "text" => Some(written(lang, l)).filter(|x| !x.trim().is_empty()),
        "number" => l
            .stat
            .as_deref()
            .map(|s| t(lang, &format!("rce-stat-{s}"), None)),
        "pictures" => l
            .what
            .as_deref()
            .map(|w| t(lang, &format!("rce-what-{w}"), None)),
        "trace" => Some(t(lang, "rce-l-trace-line", None)),
        _ => None,
    };
    (name, line)
}

/// A field that follows one part of a layer, and writes it back.
fn part(
    look: EditorLook,
    screen: &str,
    id: &str,
    read: impl Fn(&Layer) -> String + 'static,
    write: impl Fn(&mut Layer, String) + 'static,
) -> RwSignal<String> {
    let now = look.screens.with_untracked(|all| {
        all.iter()
            .find(|s| s.id == screen)
            .and_then(|s| s.layers.iter().find(|l| l.id == id))
            .map(&read)
            .unwrap_or_default()
    });
    let value = RwSignal::new(now.clone());
    let (screen, id) = (screen.to_string(), id.to_string());
    let last = StoredValue::new(now);
    Effect::new(move |_| {
        let v = value.get();
        if last.with_value(|l| *l != v) {
            last.set_value(v.clone());
            look.change_layer(&screen, &id, |l| write(l, v));
        }
    });
    value
}

/// Rows of a menu: each value, and its words.
fn options(keys: &'static [&'static str], prefix: &'static str) -> Signal<Vec<SelectOption>> {
    let ui = expect_context::<Ui>();
    Signal::derive(move || {
        keys.iter()
            .map(|k| SelectOption {
                value: (*k).into(),
                label: t(ui.lang.get(), &format!("{prefix}{k}"), None),
            })
            .collect()
    })
}

#[component]
pub fn RecapEditor(
    look: EditorLook,
    acts: EditorActs,
    pictures: StoryPictures,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let person = Memo::new(move |_| look.whose.with(|w| matches!(w, Some(Whose::Person { .. }))));
    let changed = Signal::derive(move || look.changed());
    let leaving = Leaving::page(look.open, changed, look.saving.into());
    // Closed: back to where it was opened from.
    Effect::new(move |was: Option<bool>| {
        let on = look.open.get();
        if was == Some(true) && !on {
            acts.back.run(());
        }
        on
    });
    let name = Signal::derive(move || {
        look.recap.with(|r| match r {
            Load::Ready(r) => first_name(&r.name),
            _ => String::new(),
        })
    });
    // Theirs, with the screens as they are now.
    let shown = Memo::new(move |_| {
        look.recap.with(|r| match r {
            Load::Ready(r) => {
                let mut r = r.clone();
                r.screens = look.screens.get();
                let all = r.inside.iter().chain(&r.took).cloned().collect::<Vec<_>>();
                for s in all {
                    if !r.chosen.iter().any(|c| c.id == s.id) {
                        r.chosen.push(s);
                    }
                }
                Some(r)
            }
            _ => None,
        })
    });
    // The bar of the picked screen; none when this person doesn't get it.
    let place = Memo::new(move |_| {
        let at = look.at.get();
        shown.with(|r| {
            let all = screens(ui.lang.get(), r.as_ref()?);
            steps(&all)
                .iter()
                .position(|(i, p)| all[*i].id == at && *p != Part::Light)
        })
    });
    Effect::new(move |_| {
        if let Some(p) = place.get()
            && !look.playing.get()
        {
            look.step.set(p);
        }
    });

    // The line at the top ----------------------------------------------------
    let line = move || {
        let lang = ui.lang.get();
        let message = |class: &'static str, icon: Icon, text: String, alert: bool| {
            view! {
                <p class=format!("form-message t-label-regular {class}") role=if alert { "alert" } else { "status" }>
                    <IconView icon=icon size=18 /><span>{text}</span>
                </p>
            }
        };
        if let Some(code) = look.failed.get() {
            return message(
                "form-message-error",
                Icon::Alert,
                with(lang, "rce-not-saved", &[("code", code)]),
                true,
            );
        }
        if look.saved.get() {
            return message(
                "form-message-success",
                Icon::Check,
                if look.whose.with(|w| {
                    matches!(
                        w,
                        Some(Whose::Person {
                            posted: Some(_),
                            ..
                        })
                    )
                }) {
                    with(lang, "rce-saved-for", &[("name", name.get())])
                } else {
                    t(lang, "rce-saved", None)
                },
                false,
            );
        }
        if let Some(after) = look.added.get() {
            let text = if person.get() {
                with(
                    lang,
                    "rce-added-for",
                    &[("screen", after), ("name", name.get())],
                )
            } else {
                with(lang, "rce-added", &[("screen", after)])
            };
            return message("form-message-success", Icon::Check, text, false);
        }
        let text = look.whose.with(|w| match w {
            Some(Whose::Template(x)) => {
                with(lang, "rce-template-info", &[("who", whom(lang, x, false))])
            }
            Some(Whose::Person { posted, .. }) => match posted.as_deref().and_then(Day::parse) {
                Some(d) => with(
                    lang,
                    "rce-posted",
                    &[("day", d.short_with_weekday(lang)), ("name", name.get())],
                ),
                None => with(lang, "rce-not-posted", &[("name", name.get())]),
            },
            None => String::new(),
        });
        message("rce-info", Icon::Alert, text, false)
    };
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        look.whose.with(|w| match w {
            Some(Whose::Template(x)) => template_name(lang, x),
            Some(Whose::Person { name, .. }) => with(
                lang,
                "rce-of",
                &[("name", name.clone()), ("of", of(lang, name))],
            ),
            None => String::new(),
        })
    });

    // The screens ------------------------------------------------------------
    let names = Memo::new(move |_| {
        let lang = ui.lang.get();
        look.screens.with(|all| {
            all.iter()
                .map(|s| (s.id.clone(), screen_name(lang, s)))
                .collect::<Vec<_>>()
        })
    });
    let list = move || {
        let rows = names
            .get()
            .into_iter()
            .map(|(key, label)| ReorderRow {
                key,
                label,
                caption: String::new(),
                lock: false,
            })
            .collect::<Vec<_>>();
        let on_move = Callback::new(move |(from, to): (usize, usize)| {
            if let Some(l) = look.screens.with_untracked(|s| moved(s.clone(), from, to)) {
                look.change(|s| *s = l);
            }
        });
        view! {
            <ReorderList rows=rows on_move=on_move picked=look.at.into()
                on_open=Callback::new(move |k: String| look.pick(&k)) more=Callback::new(|_| ().into_any()) />
        }
    };
    let full = Signal::derive(move || look.screens.with(Vec::len) >= SCREENS);
    let add = move || {
        view! {
            <Button label=tr("rce-add-screen") kind=ButtonKind::Secondary disabled=full
                on_click=Callback::new(move |()| look.adding.set(true)) />
        }
    };
    let phone_view = move || {
        view! {
            <Show when=move || shown.with(Option::is_some) fallback=|| view! { <div class="rce-card sk" aria-hidden="true"></div> }>
                <div class="rce-card">
                    <Show when=move || place.get().is_some() fallback=move || view! {
                        <p class="rce-without t-body">{move || with(ui.lang.get(), "rce-without", &[("name", name.get())])}</p>
                    }>
                        <Story recap=Signal::derive(move || shown.get().unwrap_or_default()) step=look.step pictures=pictures still=true
                            marked=look.layer on_layer=Callback::new(move |id: String| if !person.get_untracked() { look.layer.set(Some(id)) }) />
                    </Show>
                </div>
            </Show>
        }
    };

    // What is on one layer ---------------------------------------------------
    let text_field = move |s: &Screen, l: &Layer, label: &'static str| {
        let lang = ui.lang.get_untracked();
        let was = l.say.clone();
        // A person's text is their own words, not blanks.
        let filled = person
            .get_untracked()
            .then(|| shown.with_untracked(|r| r.as_ref().and_then(|r| said(lang, l, r))))
            .flatten();
        let own = filled.clone();
        let value = part(
            look,
            &s.id,
            &l.id,
            move |l| own.clone().unwrap_or_else(|| written(lang, l)),
            move |l, v| {
                if filled.as_ref() == Some(&v) && was.is_some() {
                    l.say = was.clone();
                    l.text = None;
                } else {
                    write(lang, l, v, was.as_deref());
                }
            },
        );
        let error = Signal::derive(move || {
            (look.tried.get() && value.with(|v| v.trim().is_empty()))
                .then(|| t(ui.lang.get(), "rce-empty", None))
        });
        (
            value,
            view! { <TextArea label=tr(label) value=value error=error /> },
        )
    };
    let choice = move |s: &Screen,
                       l: &Layer,
                       label: &'static str,
                       keys: &'static [&'static str],
                       prefix: &'static str,
                       read: fn(&Layer) -> String,
                       set: fn(&mut Layer, String)| {
        let value = part(look, &s.id, &l.id, read, set);
        view! { <Select label=tr(label) options=options(keys, prefix) value=value /> }
    };
    let anim = move |s: &Screen, l: &Layer| {
        let keys: &'static [&'static str] = match (l.kind.as_str(), l.shown.as_deref()) {
            ("number", Some("stars")) => &["stars", "rise", "fade", "none"],
            ("number", _) => &["count", "rise", "fade", "none"],
            ("pictures", _) => &["rise", "pile", "fade", "none"],
            _ => &["rise", "fade", "none"],
        };
        choice(
            s,
            l,
            "rce-anim",
            keys,
            "rce-a-",
            |l| l.anim.clone().unwrap_or_else(|| "rise".into()),
            |l, v| l.anim = Some(v),
        )
    };
    let timing = move |s: &Screen, l: &Layer| {
        view! {
            {anim(s, l)}
            <div class="rce-pair">
                {choice(s, l, "rce-starts", &["trace", "after"], "rce-starts-", |l| l.starts.clone().unwrap_or_else(|| "trace".into()), |l, v| l.starts = Some(v))}
                {choice(s, l, "rce-delay", &["0", "2", "5", "10"], "rce-delay-", |l| l.delay.unwrap_or(0).to_string(), |l, v| l.delay = v.parse().ok())}
            </div>
        }
    };
    let sheet_of = move |s: &Screen, l: &Layer| {
        let (sid, lid) = (
            StoredValue::new(s.id.clone()),
            StoredValue::new(l.id.clone()),
        );
        let single = s.kind == "picture" || l.what.as_deref() == Some("one");
        let now = Memo::new(move |_| {
            shown
                .with(|r| {
                    let r = r.as_ref()?;
                    let l = r
                        .screens
                        .iter()
                        .find(|s| sid.with_value(|i| *i == s.id))?
                        .layers
                        .iter()
                        .find(|l| lid.with_value(|i| *i == l.id))?;
                    Some(shots(l, r))
                })
                .unwrap_or_default()
        });
        let choose = Callback::new(move |()| {
            look.ticked.set(if single {
                Vec::new()
            } else {
                now.with_untracked(|l| l.iter().map(|s| s.id.clone()).collect())
            });
            look.choosing.set(Some(lid.get_value()));
        });
        let take = move |id: String| {
            let list = now.get_untracked();
            let Some(shot) = list.iter().find(|x| x.id == id).cloned() else {
                return;
            };
            let (sid, lid) = (sid.get_value(), lid.get_value());
            let was = look.screens.with_untracked(|all| {
                all.iter()
                    .find(|s| s.id == sid)
                    .and_then(|s| s.layers.iter().find(|l| l.id == lid))
                    .and_then(|l| l.items.clone())
            });
            look.change_layer(&sid, &lid, |l| {
                l.items = Some(
                    list.iter()
                        .filter(|x| x.id != id)
                        .map(|x| x.id.clone())
                        .collect(),
                );
            });
            look.removed.set(Some(Removed {
                screen: sid,
                layer: lid,
                was,
                shot,
            }));
        };
        let picture = move |x: Shot, large: bool| {
            let thumbs = if large {
                pictures.large
            } else {
                pictures.small
            };
            let id = StoredValue::new(x.id.clone());
            Effect::new(move |_| {
                if !thumbs
                    .urls
                    .with_untracked(|u| u.contains_key(&id.get_value()))
                {
                    thumbs.want.run(id.get_value());
                }
            });
            let url = move || {
                thumbs
                    .urls
                    .with(|u| id.with_value(|i| u.get(i).cloned()))
                    .filter(|u| !u.is_empty())
            };
            let label = place_of(ui.lang.get_untracked(), &x);
            (
                id,
                label.clone(),
                view! { {move || url().map(|u| view! { <img src=u alt=label.clone() /> })} },
            )
        };
        let undo = move || {
            let r = look
                .removed
                .get()
                .filter(|r| lid.with_value(|i| *i == r.layer))?;
            let what = with(
                ui.lang.get(),
                "rce-removed",
                &[("picture", place_of(ui.lang.get(), &r.shot))],
            );
            Some(view! {
                <p class="rce-undo t-label-regular" role="status">{what}" "
                    <button type="button" class="link-button" on:click=move |_| {
                        look.change_layer(&r.screen, &r.layer, |l| l.items = r.was.clone());
                        look.removed.set(None);
                    }>{tr("past-undo")}</button>
                </p>
            })
        };
        if single {
            return view! {
                {move || now.get().into_iter().next().map(|x| {
                    let (id, _, img) = picture(x, true);
                    view! {
                        <div class="rce-one">{img}</div>
                        <div class="rca-row">
                            <Button label=tr("rce-replace") kind=ButtonKind::Secondary on_click=choose />
                            <Button label=tr("rce-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |()| take(id.get_value())) />
                        </div>
                    }
                })}
                {move || now.with(Vec::is_empty).then(|| view! {
                    <Button label=tr("rce-choose") kind=ButtonKind::Secondary on_click=choose />
                })}
                {undo}
            }
            .into_any();
        }
        view! {
            <div class="rce-pictures">
                <span class="field-label t-label">{move || with(ui.lang.get(), "rce-pictures-n", &[("n", now.with(Vec::len).to_string())])}</span>
                <div class="rce-grid">
                    {move || now.get().into_iter().map(|x| {
                        let (id, label, img) = picture(x, false);
                        view! {
                            <span class="rce-thumb">{img}
                                <button type="button" class="rce-off" aria-label=with(ui.lang.get(), "rca-remove", &[("name", label)])
                                    on:click=move |_| take(id.get_value())><IconView icon=Icon::Close size=16 /></button>
                            </span>
                        }
                    }).collect_view()}
                </div>
                <Button label=tr("rce-add-pictures") kind=ButtonKind::Secondary on_click=choose />
                {undo}
            </div>
        }
        .into_any()
    };
    let number_fields = move |s: &Screen, l: &Layer| {
        let stat = part(
            look,
            &s.id,
            &l.id,
            |l| l.stat.clone().unwrap_or_default(),
            |l, v| {
                // Only stars are drawn as stars.
                if v != "stars" {
                    l.shown = Some("number".into());
                    if l.anim.as_deref() == Some("stars") {
                        l.anim = Some("count".into());
                    }
                }
                l.stat = Some(v);
            },
        );
        let shape = part(
            look,
            &s.id,
            &l.id,
            |l| l.shown.clone().unwrap_or_else(|| "number".into()),
            |l, v| {
                l.anim = Some(if v == "stars" { "stars" } else { "count" }.into());
                l.shown = Some(v);
            },
        );
        let kinds = Signal::derive(move || {
            ["number", "stars"]
                .map(|v| ChoiceOption {
                    value: v.into(),
                    label: t(ui.lang.get(), &format!("rce-as-{v}"), None),
                })
                .to_vec()
        });
        view! {
            <Select label=tr("rce-number") options=options(&STATS, "rce-stat-") value=stat />
            {move || (stat.get() == "stars").then(|| view! { <div class="choice-inline"><ChoiceGroup label=tr("rce-shown-as") options=kinds value=shape /></div> })}
        }
    };
    let gone = move |s: &Screen, l: &Layer| {
        let (sid, lid) = (s.id.clone(), l.id.clone());
        view! {
            <div class="rca-row">
                <Button label=tr("rce-remove-layer") kind=ButtonKind::Destructive on_click=Callback::new(move |()| {
                    look.layer.set(None);
                    look.change_screen(&sid, |s| s.layers.retain(|l| l.id != lid));
                }) />
            </div>
        }
    };
    let one_layer = move |s: &Screen, l: &Layer| {
        let lang = ui.lang.get_untracked();
        let fields = match l.kind.as_str() {
            "text" => {
                let (value, field) = text_field(s, l, "rce-text");
                let blank = RwSignal::new(String::new());
                let blanks = Signal::derive(move || {
                    ["name", "year", "first_day", "last_day", "workshop"]
                        .iter()
                        .map(|k| (*k, format!("rce-blank-{k}")))
                        .chain(STATS.iter().map(|k| (*k, format!("rce-stat-{k}"))))
                        .map(|(k, w)| SelectOption { value: k.into(), label: t(ui.lang.get(), &w, None) })
                        .collect::<Vec<_>>()
                });
                let put = Callback::new(move |k: String| {
                    value.update(|v| {
                        if !v.is_empty() && !v.ends_with(' ') {
                            v.push(' ');
                        }
                        v.push_str(&format!("{{{k}}}"));
                    });
                });
                view! {
                    {field}
                    <Select label=tr("rce-blank") options=blanks value=blank on_pick=put
                        shown=Signal::derive(move || Some(t(ui.lang.get(), "rce-blank-pick", None))) />
                    <div class="rce-pair">
                        {choice(s, l, "rce-style", &["display", "title", "heading", "body", "caption"], "rce-style-", |l| l.style.clone().unwrap_or_else(|| "body".into()), |l, v| l.style = Some(v))}
                        {choice(s, l, "rce-colour", &["ink", "copy", "muted", "light"], "rce-colour-", |l| l.colour.clone().unwrap_or_else(|| "ink".into()), |l, v| l.colour = Some(v))}
                    </div>
                    {timing(s, l)}
                }
                .into_any()
            }
            "number" => {
                let id = l.id.clone();
                let screen = s.id.clone();
                // The words follow the number chosen; a new way to show it, a new set of moves.
                let now = Memo::new(move |_| look.screens.with(|all| {
                    all.iter().find(|s| s.id == screen)?.layers.iter().find(|l| l.id == id).cloned()
                }).map(|l| (l.stat, l.shown)));
                let (s2, id2) = (StoredValue::new(s.id.clone()), StoredValue::new(l.id.clone()));
                view! {
                    {number_fields(s, l)}
                    {move || {
                        now.track();
                        let (s, l) = look.screens.with_untracked(|all| {
                            let s = all.iter().find(|s| s2.with_value(|i| *i == s.id))?;
                            let l = s.layers.iter().find(|l| id2.with_value(|i| *i == l.id))?;
                            Some((s.clone(), l.clone()))
                        })?;
                        let stat = l.stat.clone().unwrap_or_default();
                        Some(view! {
                            {timing(&s, &l)}
                            <p class="rca-lead t-caption">{t(ui.lang.get(), if stat == "stars" { "rce-no-stars" } else { "rce-no-other" }, None)}</p>
                        })
                    }}
                }
                .into_any()
            }
            "pictures" => view! {
                {choice(s, l, "rce-which", &["in", "one", "took"], "rce-what-", |l| l.what.clone().unwrap_or_default(), |l, v| {
                    l.count = Some(match v.as_str() { "in" => 6, "took" => 3, _ => 1 });
                    l.what = Some(v);
                })}
                {(l.what.as_deref() != Some("one")).then(|| choice(s, l, "rce-how-many", &["1", "3", "6", "9", "12"], "rce-count-", |l| l.count.unwrap_or(6).to_string(), |l, v| l.count = v.parse().ok()))}
                {timing(s, l)}
            }
            .into_any(),
            "moments" => anim(s, l).into_any(),
            _ => ().into_any(),
        };
        view! {
            <button type="button" class="rce-up t-label" on:click=move |_| look.layer.set(None)>
                <IconView icon=Icon::Back size=20 /><span>{tr("rce-layers")}</span>
            </button>
            <h2 class="t-title">{layer_said(lang, l).0}</h2>
            {fields}
            {gone(s, l)}
        }
    };

    // The background ---------------------------------------------------------
    let input = NodeRef::<leptos::html::Input>::new();
    let choose_file = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.set_value("");
            i.click();
        }
    });
    let background = move |s: &Screen| {
        let id = StoredValue::new(s.id.clone());
        let back = RwSignal::new(s.back.clone());
        let saved = StoredValue::new(s.back.clone());
        Effect::new(move |_| {
            let v = back.get();
            if saved.with_value(|b| *b == v) {
                return;
            }
            let has = look.screens.with_untracked(|all| {
                all.iter()
                    .any(|s| id.with_value(|i| *i == s.id) && s.file.is_some())
            });
            if v == "file" && !has {
                // Nothing to show before a file is there.
                choose_file.run(());
                return;
            }
            saved.set_value(v.clone());
            look.change_screen(&id.get_value(), |s| s.back = v);
        });
        let kinds = Signal::derive(move || {
            ["plain", "trace", "file"]
                .map(|v| ChoiceOption {
                    value: v.into(),
                    label: t(ui.lang.get(), &format!("rce-back-{v}"), None),
                })
                .to_vec()
        });
        let file = Memo::new(move |_| {
            look.screens.with(|all| {
                all.iter()
                    .find(|s| id.with_value(|i| *i == s.id))
                    .and_then(|s| s.file.clone())
            })
        });
        let picked = move |_| {
            if let Some(f) = input
                .get_untracked()
                .and_then(|i| i.files())
                .and_then(|l| l.get(0))
            {
                acts.file.run((id.get_value(), f));
            }
        };
        view! {
            <div class="choice-inline"><ChoiceGroup label=tr("rce-background") options=kinds value=back /></div>
            <input type="file" hidden accept="image/png,image/jpeg,image/webp,video/mp4" node_ref=input on:change=picked />
            {move || (back.get() == "file").then(|| {
                let lang = ui.lang.get();
                let sending = look.sending.get();
                let known = file.get();
                let label = known.as_ref().and_then(|f| {
                    look.recap.with(|r| match r { Load::Ready(r) => r.files.get(f).map(|b| b.name.clone()), _ => None })
                });
                let going = match &sending { Sending::Going(p) => Some(*p), _ => None };
                let wrong = match sending {
                    Sending::Failed(name, code) => {
                        let key = match code.as_str() { "F-415" => "rce-file-415", "F-413" => "rce-file-413", _ => "rce-file-failed" };
                        Some(with(lang, key, &[("name", name), ("code", code)]))
                    }
                    _ => None,
                };
                let thumb = known.clone().map(|f| {
                    if !pictures.backs.urls.with_untracked(|u| u.contains_key(&f)) {
                        pictures.backs.want.run(f.clone());
                    }
                    let video = look.recap.with(|r| matches!(r, Load::Ready(r) if r.files.get(&f).is_some_and(|b| b.video)));
                    view! {
                        <span class="rce-file-thumb">{move || pictures.backs.urls.with(|u| u.get(&f).cloned()).filter(|u| !u.is_empty() && !video)
                            .map(|u| view! { <img src=u alt="" /> })}</span>
                    }
                });
                view! {
                    <div class="rce-file">
                        {thumb}
                        <span class="t-label-regular rce-file-name" dir="auto">{match going {
                            Some(p) => with(lang, "rce-sending", &[("n", p.to_string())]),
                            None => label.unwrap_or_default(),
                        }}</span>
                        <Button label=if known.is_some() { tr("rce-replace") } else { tr("rce-choose-file") } kind=ButtonKind::Quiet
                            busy=Signal::stored(going.is_some()) disabled=offline on_click=choose_file />
                    </div>
                    {wrong.map(|w| view! {
                        <p class="form-message form-message-error t-label-regular" role="alert"><IconView icon=Icon::Alert size=18 /><span>{w}</span></p>
                    })}
                }
            })}
        }
    };

    // The screen picked ------------------------------------------------------
    let remove_screen = move |id: String| {
        view! {
            <Button label=tr("rce-remove-screen") kind=ButtonKind::Destructive
                disabled=Signal::derive(move || look.screens.with(Vec::len) < 2)
                on_click=Callback::new(move |()| {
                    let next = look.screens.with_untracked(|all| {
                        let i = all.iter().position(|s| s.id == id)?;
                        all.get(i + 1).or(all.get(i.checked_sub(1)?)).map(|s| s.id.clone())
                    });
                    look.change(|all| all.retain(|s| s.id != id));
                    look.pick(&next.unwrap_or_default());
                }) />
        }
    };
    let of_template = move |s: &Screen| {
        let id = StoredValue::new(s.id.clone());
        let rows = Memo::new(move |_| {
            let lang = ui.lang.get();
            look.screens.with(|all| {
                all.iter()
                    .find(|s| id.with_value(|i| *i == s.id))
                    .map(|s| {
                        s.layers
                            .iter()
                            .map(|l| (l.id.clone(), layer_said(lang, l)))
                            .collect::<Vec<_>>()
                    })
                    .unwrap_or_default()
            })
        });
        view! {
            <h2 class="t-title">{screen_name(ui.lang.get_untracked(), s)}</h2>
            {background(s)}
            <div class="rca-part">
                <h3 class="field-label t-label">{tr("rce-layers")}</h3>
                {move || (!rows.with(Vec::is_empty)).then(|| view! {
                    <ListCard>{rows.get().into_iter().map(|(id, (name, line))| view! {
                        <ListRow title=name caption=line.unwrap_or_default() end=RowEnd::Chevron on_click=Callback::new(move |_| look.layer.set(Some(id.clone()))) />
                    }).collect_view()}</ListCard>
                })}
                <div class="rca-row">
                    <Button label=tr("rce-add-layer") kind=ButtonKind::Secondary disabled=Signal::derive(move || rows.with(Vec::len) >= LAYERS)
                        on_click=Callback::new(move |()| look.adding_layer.set(true)) />
                </div>
            </div>
            <div class="rca-row">{remove_screen(s.id.clone())}</div>
        }
    };
    let of_person = move |s: &Screen| {
        let pictured = matches!(s.kind.as_str(), "pictures" | "took");
        let parts = s
            .layers
            .iter()
            .map(|l| match l.kind.as_str() {
                "text" => text_field(s, l, if pictured { "rce-title" } else { "rce-text" })
                    .1
                    .into_any(),
                "number" => number_fields(s, l).into_any(),
                "pictures" => sheet_of(s, l),
                _ => ().into_any(),
            })
            .collect_view();
        // One way in for the screen: that of its first layer.
        let moves = s
            .layers
            .iter()
            .find(|l| !matches!(l.kind.as_str(), "trace" | "bulb"))
            .map(|l| anim(s, l));
        view! {
            <h2 class="t-title">{screen_name(ui.lang.get_untracked(), s)}</h2>
            {parts}
            {moves}
            <div class="rce-wide">{remove_screen(s.id.clone())}</div>
        }
    };
    // Drawn again for another screen or layer, not for each letter typed.
    let which = Memo::new(move |_| {
        let at = look.at.get();
        let has = look.screens.with(|all| all.iter().any(|s| s.id == at));
        (
            at,
            look.layer.get(),
            has,
            ui.lang.get(),
            look.recap.with(|r| matches!(r, Load::Ready(_))),
        )
    });
    let panel = move || {
        let (at, on, ..) = which.get();
        let s = look
            .screens
            .with_untracked(|all| all.iter().find(|s| s.id == at).cloned())?;
        let l = on.and_then(|id| s.layers.iter().find(|l| l.id == id).cloned());
        Some(untrack(move || match l {
            Some(l) => one_layer(&s, &l).into_any(),
            None if person.get() => of_person(&s).into_any(),
            None => of_template(&s).into_any(),
        }))
    };

    // The windows ------------------------------------------------------------
    let add_screen = move |kind: &'static str| {
        let s = fresh(kind, person.get_untracked());
        let id = s.id.clone();
        let lang = ui.lang.get_untracked();
        let at = look.at.get_untracked();
        let mut after = String::new();
        look.change(|all| {
            let i = gap(all, &at);
            after = i
                .checked_sub(1)
                .and_then(|i| all.get(i))
                .map(|s| screen_name(lang, s))
                .unwrap_or_default();
            all.insert(i, s);
        });
        look.adding.set(false);
        look.pick(&id);
        look.tried.set(false);
        look.added.set(Some(after));
    };
    let kinds = move || {
        let list: &[(&str, &str, bool)] = if person.get() {
            &[
                ("own", "rce-p-text", true),
                ("picture", "rce-p-picture", true),
                ("pictures", "rce-p-pictures", true),
                ("numbers", "rce-p-number", true),
            ]
        } else {
            &[
                ("opening", "rcp-s-opening", false),
                ("year", "rcp-s-year", false),
                ("numbers", "rce-l-number", false),
                ("pictures", "rce-s-in", false),
                ("picture", "rcp-s-picture", false),
                ("took", "rce-s-took", false),
                ("own", "rcp-s-own", true),
                ("light", "rcp-s-light", false),
            ]
        };
        let lang = ui.lang.get();
        let rows = list.iter().map(|&(kind, key, line)| {
            let caption = if line { t(lang, &format!("{key}-line"), None) } else { String::new() };
            view! { <ListRow title=t(lang, key, None) caption=caption end=RowEnd::Chevron on_click=Callback::new(move |_| add_screen(kind)) /> }
        }).collect_view();
        view! { <ListCard>{rows}</ListCard> }
    };
    let layer_kinds = move || {
        let lang = ui.lang.get();
        let rows = ["text", "number", "pictures", "trace", "bulb"].map(|kind| {
            let caption = if kind == "text" { t(lang, "rce-l-text-line", None) } else { String::new() };
            view! {
                <ListRow title=t(lang, &format!("rce-l-{kind}"), None) caption=caption end=RowEnd::Chevron on_click=Callback::new(move |_| {
                    let l = fresh_layer(kind);
                    let id = l.id.clone();
                    look.change_screen(&look.at.get_untracked(), |s| s.layers.push(l));
                    look.adding_layer.set(false);
                    look.tried.set(false);
                    look.layer.set(Some(id));
                }) />
            }
        });
        view! { <ListCard>{rows.into_iter().collect_view()}</ListCard> }
    };
    let choosing = RwSignal::new(false);
    Effect::new(move |_| choosing.set(look.choosing.with(Option::is_some)));
    Effect::new(move |_| {
        if !choosing.get() && look.choosing.with_untracked(Option::is_some) {
            look.choosing.set(None);
        }
    });
    let single = move || {
        look.screens.with(|all| {
            let at = look.at.get();
            all.iter().any(|s| s.id == at && s.kind == "picture")
        })
    };
    let from = move || {
        let Load::Ready(r) = look.recap.get() else {
            return None;
        };
        let mut all = r.inside;
        for s in r.took.into_iter().chain(r.chosen) {
            if !all.iter().any(|x| x.id == s.id) {
                all.push(s);
            }
        }
        if all.is_empty() {
            return Some(view! { <p class="t-body rca-lead">{with(ui.lang.get(), "rce-no-pictures", &[("name", name.get())])}</p> }.into_any());
        }
        let alone = single();
        let tiles = all.into_iter().map(|x| {
            let id = StoredValue::new(x.id.clone());
            let label = place_of(ui.lang.get(), &x);
            Effect::new(move |_| {
                if !pictures.small.urls.with_untracked(|u| u.contains_key(&id.get_value())) {
                    pictures.small.want.run(id.get_value());
                }
            });
            let on = RwSignal::new(look.ticked.with_untracked(|l| l.contains(&x.id)));
            Effect::new(move |_| {
                let on = on.get();
                let i = id.get_value();
                if look.ticked.with_untracked(|l| l.contains(&i)) != on {
                    look.ticked.update(|l| {
                        if on && alone { l.clear(); }
                        if on { l.push(i) } else { l.retain(|x| *x != i) }
                    });
                }
            });
            // Another one was picked instead.
            Effect::new(move |_| {
                let has = look.ticked.with(|l| id.with_value(|i| l.contains(i)));
                if on.get_untracked() != has { on.set(has); }
            });
            let stop = Signal::derive(move || !alone && !on.get() && look.ticked.with(Vec::len) >= PICTURES);
            view! {
                <span class="rce-thumb">
                    {move || pictures.small.urls.with(|u| id.with_value(|i| u.get(i).cloned())).filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
                    <Checkbox checked=on label=label disabled=stop />
                </span>
            }
        }).collect_view();
        Some(view! { <div class="rce-grid rce-choose">{tiles}</div> }.into_any())
    };
    let use_them = Callback::new(move |()| {
        let Some(l) = look.choosing.get_untracked() else {
            return;
        };
        let ids = look.ticked.get_untracked();
        look.removed.set(None);
        look.change_layer(&look.at.get_untracked(), &l, |l| l.items = Some(ids));
        look.choosing.set(None);
    });
    let windows = view! {
        <Sheet open=look.adding title=tr("rce-add-screen") form=true wide=true
            actions=Box::new(move || view! { <Button label=tr("rca-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.adding.set(false)) /> }.into_any())>
            {kinds}
        </Sheet>
        <Sheet open=look.adding_layer title=tr("rce-add-layer") form=true wide=true
            actions=Box::new(move || view! { <Button label=tr("rca-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.adding_layer.set(false)) /> }.into_any())>
            {layer_kinds}
        </Sheet>
        <Sheet open=choosing title=Signal::derive(move || t(ui.lang.get(), if single() { "rce-choose" } else { "rce-add-pictures" }, None)) form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("rca-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| choosing.set(false)) />
                <Button label=tr("rce-use") on_click=use_them />
            }.into_any())>
            {move || choosing.get().then(from)}
        </Sheet>
        <Sheet open=look.resetting title=Signal::derive(move || with(ui.lang.get(), "rce-reset-ask", &[("name", name.get())])) body=tr("rce-reset-body") confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("rce-reset") kind=ButtonKind::Destructive busy=look.saving disabled=offline on_click=acts.reset />
                <Button label=tr("rca-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| look.resetting.set(false)) />
            }.into_any()) />
        <LeaveQuestion leaving=leaving title=tr("rce-leave") stay=tr("rce-stay") lost=tr("rce-lost") />
    };

    // The page ---------------------------------------------------------------
    let edited = Memo::new(move |_| {
        person.get() && look.recap.with(|r| matches!(r, Load::Ready(r) if r.edited))
    });
    let save = move || {
        view! {
            <Button label=tr("rce-save") busy=look.saving busy_label=tr("rce-saving")
                disabled=Signal::derive(move || offline.get() || !look.changed() || matches!(look.sending.get(), Sending::Going(_)))
                on_click=acts.save />
        }
    };
    let reset = move || {
        edited.get().then(|| view! { <Button label=tr("rce-reset") kind=ButtonKind::Quiet disabled=look.saving on_click=Callback::new(move |()| look.resetting.set(true)) /> })
    };
    let head = move || {
        view! {
            <Button label=tr("rce-preview") kind=ButtonKind::Quiet disabled=Signal::derive(move || shown.with(Option::is_none))
                on_click=Callback::new(move |()| { look.step.set(0); look.playing.set(true); }) />
        }
    };
    let waits = Memo::new(move |_| {
        look.recap.with(|r| match r {
            Load::Loading => 0,
            Load::Error(_) => 1,
            _ => 2,
        })
    });
    let body = move || {
        match waits.get() {
        0 => view! { <ListCard>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard> }.into_any(),
        1 => {
            let code = look.recap.with_untracked(|r| match r { Load::Error(c) => c.clone(), _ => String::new() });
            load_error(ui.lang.get(), "rca-theirs-not-loaded", code, acts.retry).into_any()
        }
        _ => view! {
            {line}
            <div class="rce-three">
                <div class="rce-list"><h2 class="field-label t-label">{tr("rca-screens")}</h2>{list}{add()}</div>
                {phone_view()}
                <div class="rce-panel">{panel}</div>
            </div>
        }
        .into_any(),
    }
    };
    let play = StoryActs {
        close: Callback::new(move |()| look.playing.set(false)),
        all: Callback::new(|()| ()),
        open: Callback::new(|_| ()),
        save: Callback::new(|()| ()),
    };
    let story = Signal::derive(move || shown.get().map_or(Load::Loading, Load::Ready));
    let back = leaving.close();
    view! {
        <Show when=move || look.playing.get() fallback=move || {
            let nav = view! { <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |()| back.run(())) /> };
            if phone {
                view! {
                    <div class="ct ct-phone rca rce">
                        <div class="auth-nav give-nav ct-nav">{nav}</div>
                        <div class="ct-page">
                            <div class="rce-head"><h1 class="t-large-title">{title}</h1>{head()}</div>
                            {body}
                            {reset}
                        </div>
                        <div class="ct-form-bar">{save()}</div>
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="rca rce pc-page">
                        <nav class="auth-nav give-nav">{nav}</nav>
                        <div class="cs-head"><h1 class="t-large-title">{title}</h1><div class="rca-row">{reset}{head()}{save()}</div></div>
                        {body}
                    </div>
                }.into_any()
            }
        }>
            <RecapPage state=story year=Signal::derive(move || shown.with(|r| r.as_ref().map_or(0, |r| r.year))) step=look.step pictures=pictures
                acts=play saved=Signal::stored(None) saving=Signal::stored(false) phone=phone on_retry=acts.retry />
        </Show>
        {windows}
    }
}

/// "Open day, Sat 12 Dec".
fn place_of(lang: Lang, x: &Shot) -> String {
    let day = Day::parse(&x.day)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_default();
    format!("{}{}{day}", x.album, crate::screens::contacts::comma(lang))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Vec<Screen> {
        ["opening", "year", "light"]
            .map(|k| Screen {
                id: k.into(),
                kind: k.into(),
                back: "trace".into(),
                ..Default::default()
            })
            .to_vec()
    }

    #[test]
    fn a_new_screen_comes_before_the_light() {
        assert_eq!(gap(&some(), "opening"), 1);
        assert_eq!(gap(&some(), "light"), 2);
        assert_eq!(gap(&some(), ""), 2);
        assert_eq!(gap(&[], ""), 0);
    }

    #[test]
    fn the_apps_words_stay_the_apps() {
        let mut l = Layer {
            kind: "text".into(),
            say: Some("opening".into()),
            ..Default::default()
        };
        write(Lang::En, &mut l, "Hello".into(), Some("opening"));
        assert_eq!(
            (l.say.clone(), l.text.clone()),
            (None, Some("Hello".into()))
        );
        write(
            Lang::En,
            &mut l,
            say_blank(Lang::En, "opening"),
            Some("opening"),
        );
        assert_eq!((l.say, l.text), (Some("opening".into()), None));
    }

    #[test]
    fn an_empty_text_is_found() {
        let mut all = some();
        assert_eq!(first_empty(&all), None);
        all[1].layers.push(Layer {
            id: "x".into(),
            kind: "text".into(),
            text: Some("  ".into()),
            ..Default::default()
        });
        assert_eq!(first_empty(&all), Some(("year".into(), "x".into())));
    }
}
