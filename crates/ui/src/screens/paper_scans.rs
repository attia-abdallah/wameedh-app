//! The scans of an official paper (P7.08): the ones a form or an answer has, on their way to
//! the club's Drive (292:43530, 292:43587); a small picture of each; and one opened large.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::papers::Scan;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, stopped, wrong_type};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::Sent;
use crate::screens::contacts::whole;
use crate::screens::page_camera::{Camera, PageCamera};

/// The biggest scan the server takes, in MB.
pub const LIMIT_MB: u32 = 25;

/// Pictures of scans, by their id, the large ones after "large ": the Drive draws them, and
/// `None` is one it has none for.
#[derive(Clone, Copy)]
pub struct Shots {
    pub urls: RwSignal<HashMap<String, Option<String>>>,
    pub want: Callback<String>,
}

impl Shots {
    fn large(id: &str) -> String {
        format!("large {id}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Page {
    key: u32,
    name: RwSignal<String>,
    mime: RwSignal<String>,
    /// The file as this device has it, to show it at once.
    src: RwSignal<Option<String>>,
    pub sent: RwSignal<Sent>,
}

/// What is wrong with a file that was picked, so it wasn't added.
#[derive(Debug, Clone, PartialEq)]
enum Refused {
    Large(String, f64),
    Kind,
}

/// The scans being written, in order.
#[derive(Clone, Copy)]
pub struct Pages {
    list: RwSignal<Vec<Page>>,
    refused: RwSignal<Option<Refused>>,
    /// Sent or taken off since the last save: those no paper has go to the trash.
    pub loose: RwSignal<Vec<String>>,
    /// Save was pressed while some were on their way.
    pub waits: RwSignal<bool>,
    /// Kept to send them again.
    files: StoredValue<HashMap<u32, web_sys::File>, LocalStorage>,
    next: StoredValue<u32>,
    /// Where it was made: its pages live as long as it does.
    owner: StoredValue<Option<Owner>>,
}

/// Sends a page's file.
pub type SendPage = Callback<(Pages, Page, web_sys::File)>;

impl Pages {
    pub fn new() -> Self {
        Self {
            list: RwSignal::new(Vec::new()),
            refused: RwSignal::new(None),
            loose: RwSignal::new(Vec::new()),
            waits: RwSignal::new(false),
            files: StoredValue::new_local(HashMap::new()),
            next: StoredValue::new(0),
            owner: StoredValue::new(Owner::current()),
        }
    }

    fn push(&self, name: &str, mime: &str, src: Option<String>, sent: Sent) -> Page {
        self.next.update_value(|n| *n += 1);
        let key = self.next.get_value();
        let make = || Page {
            key,
            name: RwSignal::new(name.into()),
            mime: RwSignal::new(mime.into()),
            src: RwSignal::new(src),
            sent: RwSignal::new(sent),
        };
        let page = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.list.update(|l| l.push(page));
        page
    }

    /// The ones a paper has.
    pub fn fill(&self, scans: &[Scan]) {
        self.empty();
        for s in scans {
            let sent = Sent {
                id: Some(s.id.clone()),
                ..Sent::default()
            };
            self.push(&s.name, &s.mime, None, sent);
        }
    }

    pub fn empty(&self) {
        for p in self.list.get_untracked() {
            if let Some(u) = p.src.try_get_untracked().flatten() {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
        self.list.set(Vec::new());
        self.refused.set(None);
        self.waits.set(false);
        self.files.set_value(HashMap::new());
    }

    fn add(&self, f: web_sys::File, send: SendPage) {
        self.refused.set(None);
        let mime = f.type_();
        if !mime.starts_with("image/") && mime != "application/pdf" {
            self.refused.set(Some(Refused::Kind));
            return;
        }
        if f.size() > f64::from(LIMIT_MB) * 1_000_000.0 {
            self.refused.set(Some(Refused::Large(f.name(), f.size())));
            return;
        }
        let src = web_sys::Url::create_object_url_with_blob(&f)
            .ok()
            .filter(|_| mime.starts_with("image/"));
        let going = Sent {
            size: f.size() as u64,
            going: Some(0),
            ..Sent::default()
        };
        let page = self.push(&f.name(), &mime, src, going);
        self.files.update_value(|m| {
            m.insert(page.key, f.clone());
        });
        send.run((*self, page, f));
    }

    fn again(&self, send: SendPage) {
        for p in self.list.get_untracked() {
            if p.sent.with_untracked(|s| s.failed.is_none()) {
                continue;
            }
            if let Some(f) = self.files.with_value(|m| m.get(&p.key).cloned()) {
                p.sent.update(|s| {
                    s.failed = None;
                    s.going = Some(0);
                });
                send.run((*self, p, f));
            }
        }
    }

    fn remove(&self, p: Page) {
        if let Some(id) = p.sent.with_untracked(|s| s.id.clone()) {
            self.loose.update(|l| {
                if !l.contains(&id) {
                    l.push(id);
                }
            });
        }
        if let Some(u) = p.src.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&u);
        }
        self.files.update_value(|m| {
            m.remove(&p.key);
        });
        self.list.update(|l| l.retain(|x| x.key != p.key));
    }

    /// Still there: it wasn't taken off, nor its form closed for good.
    pub fn has(&self, p: Page) -> bool {
        self.list
            .try_with_untracked(|l| l.iter().any(|x| x.key == p.key))
            .unwrap_or(false)
    }

    pub fn count(&self) -> usize {
        self.list.with(Vec::len)
    }

    /// The ones on their way.
    pub fn going(&self) -> usize {
        self.list.with(|l| {
            l.iter()
                .filter(|p| p.sent.with(|s| s.going.is_some()))
                .count()
        })
    }

    /// Debug addresses: how Figma's two scans are doing.
    pub fn show_state(&self, state: &str) {
        let n = match state {
            "uploading" | "stopped" | "notsaved" | "formoffline" => 2,
            "camera" => 1,
            _ => 0,
        };
        for id in ["one", "two"].into_iter().take(n) {
            let sent = Sent {
                id: Some(id.into()),
                going: (state == "uploading").then_some(40),
                failed: (state == "stopped" && id == "two").then(|| "F-500".into()),
                ..Sent::default()
            };
            self.push(&format!("{id}.jpg"), "image/jpeg", None, sent);
        }
        if state == "toobig" {
            let big = Refused::Large("scan.pdf".into(), 30_400_000.0);
            self.refused.set(Some(big));
        }
    }

    /// The code of the first that didn't get there.
    pub fn failed(&self) -> Option<String> {
        self.list
            .with(|l| l.iter().find_map(|p| p.sent.with(|s| s.failed.clone())))
    }

    /// What a paper is saved with.
    pub fn written(&self) -> Vec<Scan> {
        self.list.with(|l| {
            l.iter()
                .filter_map(|p| {
                    Some(Scan {
                        id: p.sent.with(|s| s.id.clone())?,
                        name: p.name.get(),
                        mime: p.mime.get(),
                    })
                })
                .collect()
        })
    }
}

/// A small picture of a scan; its name on a blank page while there is none.
#[component]
fn Small(
    #[prop(into)] src: Signal<Option<String>>,
    /// Nothing says it can be drawn: a PDF just picked, or one the Drive has no picture of.
    #[prop(into)]
    named: Signal<Option<String>>,
) -> impl IntoView {
    move || match src.get() {
        Some(s) => view! { <img class="of-scan" src=s alt="" /> }.into_any(),
        None => view! {
            <span class="of-scan of-blank t-caption" dir="auto">{named.get()}</span>
        }
        .into_any(),
    }
}

/// Where a scan's small picture is, once there is one, and its name when there is none.
fn small(
    shots: Shots,
    id: impl Fn() -> Option<String> + Send + Sync + Copy + 'static,
    name: impl Fn() -> String + Send + Sync + Copy + 'static,
) -> (Signal<Option<String>>, Signal<Option<String>>) {
    Effect::new(move |_| {
        if let Some(id) = id() {
            shots.want.run(id);
        }
    });
    let got = move || id().and_then(|id| shots.urls.with(|m| m.get(&id).cloned()));
    (
        Signal::derive(move || got().flatten()),
        Signal::derive(move || (got() == Some(None)).then(name)),
    )
}

/// The scans of a paper, or of an answer; one opens large.
#[component]
pub fn ScanRow(
    scans: Vec<Scan>,
    shots: Shots,
    #[prop(into)] offline: Signal<bool>,
    on_open: Callback<(Vec<Scan>, usize)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let n = scans.len();
    let all = StoredValue::new(scans.clone());
    let each = scans
        .into_iter()
        .enumerate()
        .map(|(i, s)| {
            let s = StoredValue::new(s);
            let (src, named) = small(
                shots,
                move || Some(s.with_value(|s| s.id.clone())),
                move || s.with_value(|s| s.name.clone()),
            );
            let label = move || page_of(ui, i, n);
            view! {
                <button type="button" class="of-open" aria-label=label
                    disabled=move || offline.get() && src.get().is_none()
                    on:click=move |_| on_open.run((all.get_value(), i))>
                    <Small src=src named=named />
                </button>
            }
        })
        .collect_view();
    view! { <div class="of-scans">{each}</div> }
}

fn page_of(ui: Ui, i: usize, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("i", i as u32 + 1);
    a.set("n", n as u32);
    t(ui.lang.get(), "of-page-of", Some(&a))
}

/// The buttons that add scans, the ones there are with Remove, and how they are doing. Without
/// a connection pages can still be added: they say they didn't get there, with Retry.
#[component]
pub fn PagesField(
    pages: Pages,
    shots: Shots,
    phone: bool,
    on_send: SendPage,
    /// One button first, "Add the answer's scan"; a phone then has both ways (292:43358).
    #[prop(optional)]
    one_way: bool,
    /// Debug pages: the camera open, and what it says.
    #[prop(optional_no_strip)]
    camera_start: Option<Camera>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<leptos::html::Input>::new();
    let camera = RwSignal::new(camera_start.is_some());
    let asked = RwSignal::new(false);
    let choose = Callback::new(move |_: ()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        if let Some(files) = i.files() {
            for n in 0..files.length() {
                if let Some(f) = files.get(n) {
                    pages.add(f, on_send);
                }
            }
        }
        // Picking the same file again must count as a change.
        i.set_value("");
    };
    let ways = move || {
        if one_way && !(asked.get() || phone && pages.count() > 0) {
            let first = Callback::new(move |_| {
                if phone {
                    asked.set(true);
                } else {
                    choose.run(());
                }
            });
            return view! {
                <Button label=tr("of-answer-scan") kind=ButtonKind::Secondary on_click=first />
            }
            .into_any();
        }
        view! {
            {phone.then(|| view! {
                <Button label=tr("of-scan") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| camera.set(true)) />
            })}
            <Button label=tr("of-upload") kind=ButtonKind::Secondary on_click=choose />
        }
        .into_any()
    };
    let one = move |p: Page| {
        let (drawn, named) = small(
            shots,
            // Its own file is shown while there is one.
            move || {
                p.sent
                    .with(|s| s.id.clone())
                    .filter(|_| p.src.get().is_none())
            },
            move || p.name.get(),
        );
        let src = Signal::derive(move || p.src.get().or_else(|| drawn.get()));
        let named = Signal::derive(move || {
            named
                .get()
                .or_else(|| (p.mime.get() == "application/pdf").then(|| p.name.get()))
        });
        view! {
            <li class="of-page" class:of-page-failed=move || p.sent.with(|s| s.failed.is_some())>
                <Small src=src named=named />
                <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=Callback::new(move |_| pages.remove(p)) />
            </li>
        }
    };
    let note = move || {
        let lang = ui.lang.get();
        let line = |error: bool, text: String, retry: bool| {
            view! {
                <div class="form-message t-label-regular of-note" class:form-message-error=error
                    class:of-note-retry=retry role=if error { "alert" } else { "status" }>
                    <IconView icon=Icon::Alert size=18 />
                    <span>{text}</span>
                    {retry.then(|| view! {
                        <Button label=tr("up-retry") kind=ButtonKind::Quiet
                            on_click=Callback::new(move |_| pages.again(on_send)) />
                    })}
                </div>
            }
        };
        match pages.refused.get() {
            Some(Refused::Large(name, size)) => {
                let mut a = FluentArgs::new();
                a.set("name", name);
                a.set("size", (size / 1_000_000.0).ceil() as u32);
                a.set("n", LIMIT_MB);
                let key = if phone {
                    "of-too-big-phone"
                } else {
                    "of-too-big"
                };
                return Some(line(true, whole(&t(lang, key, Some(&a))), false));
            }
            Some(Refused::Kind) => {
                return Some(line(
                    true,
                    wrong_type(lang, &t(lang, "of-kinds", None), true),
                    false,
                ));
            }
            None => {}
        }
        if let Some(code) = pages.failed() {
            let text = if code == "F-500" {
                stopped(lang)
            } else {
                let mut a = FluentArgs::new();
                a.set("code", whole(&code));
                t(lang, "of-not-sent", Some(&a))
            };
            return Some(line(true, text, true));
        }
        let n = pages.going();
        (n > 0).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", n as u32);
            line(false, t(lang, "of-uploading", Some(&a)), false)
        })
    };
    let any = Memo::new(move |_| pages.count() > 0);
    view! {
        <div class="of-ways">{ways}</div>
        <input type="file" hidden multiple accept="image/*,application/pdf" node_ref=input on:change=on_pick />
        <Show when=move || any.get()>
            <ul class="of-pages"><For each=move || pages.list.get() key=|p| p.key let:p>{one(p)}</For></ul>
        </Show>
        {note}
        {phone.then(|| view! {
            <PageCamera open=camera taken=Signal::derive(move || pages.count())
                on_page=Callback::new(move |f| pages.add(f, on_send)) start=camera_start />
        })}
    }
}

/// The scans open large, and the one shown.
#[derive(Clone, Copy)]
pub struct Viewer {
    pub open: RwSignal<Option<(Vec<Scan>, usize)>>,
    /// The code when one couldn't be downloaded.
    pub failed: RwSignal<Option<String>>,
}

impl Viewer {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(None),
            failed: RwSignal::new(None),
        }
    }
    pub fn show(&self, scans: Vec<Scan>, at: usize) {
        self.failed.set(None);
        self.open.set(Some((scans, at)));
    }
}

/// A scan as large as the window lets it be, over everything (1032:92654, phone 1032:92984);
/// pressed, it is twice as wide to read the small print.
#[component]
pub fn ScanView(
    viewer: Viewer,
    shots: Shots,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    on_download: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let near = RwSignal::new(false);
    let open = viewer.open;
    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        let is = open.with(Option::is_some);
        if is && !d.open() {
            let _ = d.show_modal();
        } else if !is && d.open() {
            d.close();
        }
    });
    let now = Memo::new(move |_| open.with(|o| o.as_ref().and_then(|(s, i)| s.get(*i).cloned())));
    Effect::new(move |_| {
        if let Some(s) = now.get() {
            near.set(false);
            shots.want.run(s.id.clone());
            shots.want.run(Shots::large(&s.id));
        }
    });
    // The small one until the large one is there.
    let src = Signal::derive(move || {
        let id = now.with(|s| s.as_ref().map(|s| s.id.clone()))?;
        shots.urls.with(|m| {
            let of = |k: &str| m.get(k).cloned().flatten();
            of(&Shots::large(&id)).or_else(|| of(&id))
        })
    });
    let step = move |by: i32| {
        viewer.failed.set(None);
        open.update(|o| {
            if let Some((s, i)) = o {
                let to = *i as i32 + by;
                if (0..s.len() as i32).contains(&to) {
                    *i = to as usize;
                }
            }
        })
    };
    let at = move || open.with(|o| o.as_ref().map_or((0, 0), |(s, i)| (*i, s.len())));
    let close = Callback::new(move |_: ()| open.set(None));
    let places = move || {
        let (i, n) = at();
        // A PDF has pages of its own: its name says more than a number.
        let pdf = now.with(|s| s.as_ref().filter(|s| !s.picture()).map(|s| s.name.clone()));
        let says = pdf.unwrap_or_else(|| page_of(ui, i, n));
        let arrow = move |by: i32, label: &'static str, icon: Icon| {
            let ends = if by < 0 { i == 0 } else { i + 1 >= n };
            view! { <IconButton icon=icon label=tr(label) disabled=ends on_click=Callback::new(move |_| step(by)) /> }
        };
        (n > 1 || says.contains('.')).then(|| {
            view! {
                <div class="of-places">
                    {(n > 1).then(|| arrow(-1, "of-page-before", Icon::ChevronStart))}
                    <span class="t-caption" role="status"><bdi>{says}</bdi></span>
                    {(n > 1).then(|| arrow(1, "of-page-after", Icon::Chevron))}
                </div>
            }
        })
    };
    let failed = move || {
        let mut a = FluentArgs::new();
        a.set("code", whole(&viewer.failed.get()?));
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), "ct-file-not-opened", Some(&a))}</span>
            </p>
        })
    };
    view! {
        <dialog class="of-view" class:of-view-phone=phone node_ref=dialog aria-label=tr("of-h-title")
            on:cancel=move |ev: leptos::ev::Event| { ev.prevent_default(); open.set(None); }
            on:keydown=move |ev| {
                let ltr = ui.lang.get_untracked() != wameedh_core::Lang::Ar;
                match ev.key().as_str() {
                    "ArrowRight" => step(if ltr { 1 } else { -1 }),
                    "ArrowLeft" => step(if ltr { -1 } else { 1 }),
                    _ => {}
                }
            }>
            <div class="of-view-bar">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=close />
                {(!phone).then(|| places)}
                <Button label=tr("pi-download") kind=ButtonKind::Quiet disabled=offline
                    on_click=Callback::new(move |_| {
                        if let Some(s) = now.get_untracked() {
                            viewer.failed.set(None);
                            on_download.run(s.id);
                        }
                    }) />
            </div>
            {failed}
            <div class="of-view-page" class:of-view-near=move || near.get()>
                {move || match src.get() {
                    Some(s) => view! {
                        <button type="button" class="of-view-scan" aria-label=tr("of-closer")
                            aria-pressed=move || near.get().to_string() on:click=move |_| near.update(|n| *n = !*n)>
                            <img src=s alt="" />
                        </button>
                    }.into_any(),
                    None => view! {
                        <span class="of-blank of-view-blank t-body" dir="auto">
                            {now.with(|s| s.as_ref().map(|s| s.name.clone()))}
                        </span>
                    }.into_any(),
                }}
            </div>
            {phone.then(|| places)}
        </dialog>
    }
}
