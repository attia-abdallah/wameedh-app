//! P5.02 Upload pictures (phone 160:1138 to 160:1827, PC 161:1353 to 161:3988): 1 Where,
//! 2 Check, 3 Upload, then Done. The upload belongs to the app, not to this page, so it goes
//! on when the page is left. Files go one at a time: a lost connection stops one, not all.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::media::{Step as Named, TeamMember, UploadForm, UploadPlace};
use wameedh_supa::people::FoundPerson;
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::wasm_bindgen;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Select, SelectOption, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::length;
use crate::screens::no_posts::Finder;
use crate::screens::search::plain;
use crate::screens::tagging::FoundPeople;
use crate::screens::who_sees::{PEOPLE, SeenBy, SeenBySheet, seen_names, who_sees};
use crate::shared::drive::{percent, send};
use crate::shared::load::Load;

// A small JPEG of a picture, or of a video a moment after it starts, and the video's length:
// [data URL, seconds], or null when this device can't open the file (a HEIC in most
// browsers). The server then makes the copy itself.
#[wasm_bindgen(inline_js = r#"
export async function small_copy(file, video) {
  const url = URL.createObjectURL(file);
  const late = new Promise((r) => setTimeout(() => r(null), 15000));
  const draw = (el, w, h) => {
    if (!w || !h) return null;
    const k = Math.min(1, 640 / Math.max(w, h));
    const c = document.createElement('canvas');
    c.width = Math.max(1, Math.round(w * k)); c.height = Math.max(1, Math.round(h * k));
    c.getContext('2d').drawImage(el, 0, 0, c.width, c.height);
    return c.toDataURL('image/jpeg', 0.82);
  };
  const work = (async () => {
    if (!video) {
      const img = new Image();
      img.src = url;
      await img.decode();
      return [draw(img, img.naturalWidth, img.naturalHeight), undefined];
    }
    const v = document.createElement('video');
    v.muted = true; v.playsInline = true; v.preload = 'auto';
    await new Promise((ok, no) => { v.onloadeddata = ok; v.onerror = no; v.src = url; });
    const seconds = Number.isFinite(v.duration) ? Math.round(v.duration) : undefined;
    await new Promise((ok) => { v.onseeked = ok; v.currentTime = Math.min(1, (v.duration || 2) / 2); });
    const shot = draw(v, v.videoWidth, v.videoHeight);
    v.removeAttribute('src'); v.load();
    return [shot, seconds];
  })().catch(() => null);
  const got = await Promise.race([work, late]);
  URL.revokeObjectURL(url);
  return got;
}
"#)]
extern "C" {
    async fn small_copy(file: &web_sys::File, video: bool) -> wasm_bindgen::JsValue;
}

/// The small JPEG of a picture in base64, for the server; None when this device can't open it.
pub(crate) async fn small_jpeg(file: &web_sys::File) -> Option<String> {
    let got = small_copy(file, false).await;
    let url = got.dyn_ref::<js_sys::Array>()?.get(0).as_string()?;
    let (_, b) = url.split_once("base64,")?;
    (b.len() < 480_000).then(|| b.to_string())
}

const ACCEPT: &str =
    "image/jpeg,image/png,image/heic,image/heif,.heic,.heif,video/mp4,video/quicktime,.mov";

pub type FormState = Load<UploadForm>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Where,
    Check,
    Sending,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Waiting,
    Sending(u8),
    Done,
    Failed,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Picked {
    pub key: u32,
    pub name: String,
    pub size: u64,
    pub video: bool,
    pub status: RwSignal<Status>,
    /// The small copy as a data URL, once made, and a video's length.
    pub small: RwSignal<Option<String>>,
    pub seconds: RwSignal<Option<u32>>,
    /// Whether the small copy was tried.
    pub tried: RwSignal<bool>,
}

/// A file that wasn't added, with why (F-413, F-415).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refused {
    pub name: String,
    pub size: u64,
    pub video: bool,
    pub code: &'static str,
}

/// One upload, from choosing where to done.
#[derive(Clone, Copy)]
pub struct Uploads {
    pub form: RwSignal<FormState>,
    pub step: RwSignal<Step>,
    pub album: RwSignal<String>,
    pub session: RwSignal<String>,
    pub shared: RwSignal<String>,
    /// Who sees them, for specific people.
    pub seen_by: RwSignal<Vec<Named>>,
    pub seen: SeenBy,
    /// A person's id, or "other".
    pub photographer: RwSignal<String>,
    /// Under Other: the name typed, and the members it finds.
    pub other: Finder,
    /// A member found that way, who joins the list.
    pub member: RwSignal<Option<TeamMember>>,
    pub no_album: RwSignal<bool>,
    pub files: RwSignal<Vec<Picked>>,
    pub refused: RwSignal<Vec<Refused>>,
    /// Google Drive refused a file (F-502): the rest wait for Try again.
    pub drive_refused: RwSignal<bool>,
    going: RwSignal<bool>,
    /// Which run is sending: one that was stopped never goes on beside the next.
    run: StoredValue<u32>,
    next_key: StoredValue<u32>,
    blobs: StoredValue<HashMap<u32, web_sys::File>, LocalStorage>,
    sending: StoredValue<Option<web_sys::XmlHttpRequest>, LocalStorage>,
}

/// "picture" or "video" (true), by the file's ending; phones often give HEIC no type.
pub fn kind_of(name: &str) -> Option<bool> {
    match name.rsplit_once('.')?.1.to_lowercase().as_str() {
        "jpg" | "jpeg" | "png" | "heic" | "heif" => Some(false),
        "mp4" | "mov" => Some(true),
        _ => None,
    }
}

/// "4.1 MB", "2.1 GB", "1 GB"; whole megabytes for a total ("48 MB"). Counted as phones do,
/// 1 MB = 1,000,000 bytes.
pub fn size_text(lang: Lang, bytes: u64, whole: bool) -> String {
    let (n, key) = if bytes >= 1_000_000_000 {
        (bytes as f64 / 1e9, "ul-gb")
    } else {
        (bytes as f64 / 1e6, "ul-mb")
    };
    let unit = t(lang, key, None);
    let mut s = if whole && key == "ul-mb" {
        format!("{}", n.round().max(1.0))
    } else {
        format!("{:.1}", n.max(0.1))
    };
    if key == "ul-gb"
        && let Some(short) = s.strip_suffix(".0")
    {
        s = short.to_string();
    }
    if lang == Lang::Fr {
        s = s.replace('.', ",");
    }
    format!("{s} {unit}")
}

/// Why a file can't be added, if it can't.
pub fn refusal(form: &UploadForm, name: &str, size: u64) -> Result<bool, &'static str> {
    let video = kind_of(name).ok_or("F-415")?;
    let limit = if video {
        form.videos_limit
    } else {
        form.pictures_limit
    };
    if limit.is_some_and(|l| size > l) {
        return Err("F-413");
    }
    Ok(video)
}

impl Uploads {
    pub fn new() -> Self {
        Self {
            form: RwSignal::new(FormState::Loading),
            step: RwSignal::new(Step::Where),
            album: RwSignal::new(String::new()),
            session: RwSignal::new(String::new()),
            shared: RwSignal::new("album".into()),
            seen_by: RwSignal::new(Vec::new()),
            seen: SeenBy::new(),
            photographer: RwSignal::new(String::new()),
            other: Finder::new(),
            member: RwSignal::new(None),
            no_album: RwSignal::new(false),
            files: RwSignal::new(Vec::new()),
            refused: RwSignal::new(Vec::new()),
            drive_refused: RwSignal::new(false),
            going: RwSignal::new(false),
            run: StoredValue::new(0),
            next_key: StoredValue::new(0),
            blobs: StoredValue::new_local(HashMap::new()),
            sending: StoredValue::new_local(None),
        }
    }

    /// Back to step 1 for another upload; where they went stays chosen.
    pub fn again(self) {
        self.files.set(Vec::new());
        self.refused.set(Vec::new());
        self.blobs.set_value(HashMap::new());
        self.drive_refused.set(false);
        self.step.set(Step::Where);
    }

    pub fn going(self) -> bool {
        self.going.get()
    }

    fn count(self, f: impl Fn(Status) -> bool) -> usize {
        self.files
            .with(|v| v.iter().filter(|p| f(p.status.get())).count())
    }

    fn chosen(self) -> Option<wameedh_supa::media::UploadAlbum> {
        let id = self.album.get();
        self.form.with(|f| match f {
            FormState::Ready(f) => f.albums.iter().find(|a| a.id == id).cloned(),
            _ => None,
        })
    }

    /// Under Other: members, then names typed before. Nothing once one of them is written.
    fn suggested(self) -> Vec<FoundPerson> {
        let typed = plain(self.other.words.get().trim());
        if typed.chars().count() < 3 {
            return Vec::new();
        }
        let mut all = self.other.found.get();
        let names = self.form.with(|f| match f {
            FormState::Ready(f) => f
                .names
                .iter()
                .filter(|n| plain(n).contains(&typed))
                .take(5)
                .cloned()
                .collect(),
            _ => Vec::new(),
        });
        if names.iter().any(|n| plain(n) == typed) {
            return Vec::new();
        }
        all.extend(names.into_iter().map(|name| FoundPerson {
            id: String::new(),
            name,
            username: None,
            ..Default::default()
        }));
        all
    }

    /// A member is the photographer; a name fills the field.
    fn suggestion(self, p: FoundPerson) {
        if p.id.is_empty() {
            self.other.words.set(p.name);
            return;
        }
        self.photographer.set(p.id.clone());
        self.member.set(Some(TeamMember {
            id: p.id,
            name: p.name,
        }));
        self.other.words.set(String::new());
    }

    /// Files picked or dropped: each is checked, then shown in step 2.
    pub fn add(self, picked: Vec<web_sys::File>) {
        let FormState::Ready(form) = self.form.get_untracked() else {
            return;
        };
        if picked.is_empty() {
            return;
        }
        self.refused.set(Vec::new());
        for file in picked {
            let (name, size) = (file.name(), file.size() as u64);
            match refusal(&form, &name, size) {
                Err(code) => self.refused.update(|r| {
                    r.push(Refused {
                        video: kind_of(&name) == Some(true),
                        name,
                        size,
                        code,
                    })
                }),
                Ok(video) => {
                    let key = self.next_key.get_value();
                    self.next_key.set_value(key + 1);
                    self.blobs.update_value(|b| {
                        b.insert(key, file);
                    });
                    self.files.update(|v| {
                        v.push(Picked {
                            key,
                            name,
                            size,
                            video,
                            status: RwSignal::new(Status::Waiting),
                            small: RwSignal::new(None),
                            seconds: RwSignal::new(None),
                            tried: RwSignal::new(false),
                        })
                    });
                }
            }
        }
        self.step.set(Step::Check);
        // One after the other: twelve camera pictures opened at once is a lot of memory.
        leptos::task::spawn_local(async move {
            for p in self.files.get_untracked() {
                self.make_small(&p).await;
            }
        });
    }

    async fn make_small(self, p: &Picked) {
        if p.tried.get_untracked() {
            return;
        }
        p.tried.set(true);
        let Some(file) = self.blobs.with_value(|b| b.get(&p.key).cloned()) else {
            return;
        };
        let got = small_copy(&file, p.video).await;
        let Some(pair) = got.dyn_ref::<js_sys::Array>() else {
            return;
        };
        if let Some(url) = pair.get(0).as_string() {
            p.small.set(Some(url));
        }
        if let Some(s) = pair.get(1).as_f64() {
            p.seconds.set(Some(s as u32));
        }
    }

    fn place(self) -> UploadPlace {
        let by = self.photographer.get_untracked();
        let session = self.session.get_untracked();
        UploadPlace {
            album: self.album.get_untracked(),
            session: (!session.is_empty()).then_some(session),
            shared_with: self.shared.get_untracked(),
            seen_by: if self.shared.with_untracked(|v| v == PEOPLE) {
                self.seen_by
                    .with_untracked(|l| l.iter().map(|p| p.id.clone()).collect())
            } else {
                Vec::new()
            },
            photographer: (by != "other" && !by.is_empty()).then(|| by.clone()),
            photographer_name: (by == "other")
                .then(|| self.other.words.get_untracked().trim().to_string())
                .filter(|n| !n.is_empty()),
        }
    }

    /// Sends every waiting file. `on_added` runs after each one that lands.
    pub fn send(self, account: crate::session::Account, on_added: Callback<()>) {
        self.drive_refused.set(false);
        self.refused.set(Vec::new());
        self.step.set(Step::Sending);
        if self.going.get_untracked() {
            return;
        }
        self.going.set(true);
        let run = self.run.get_value() + 1;
        self.run.set_value(run);
        let stopped = move || self.run.get_value() != run;
        leptos::task::spawn_local(async move {
            let place = self.place();
            loop {
                if stopped() {
                    return;
                }
                let next = self.files.with_untracked(|v| {
                    v.iter()
                        .find(|p| p.status.get_untracked() == Status::Waiting)
                        .cloned()
                });
                let Some(p) = next else { break };
                if !window().navigator().on_line() {
                    pause(2000).await;
                    continue;
                }
                self.make_small(&p).await;
                if stopped() {
                    return;
                }
                p.status.set(Status::Sending(0));
                let got = self.send_one(account, &place, &p).await;
                if stopped() {
                    // Stopped by hand just as this one landed: it is in its album already.
                    if got.is_ok() {
                        self.files.update(|v| v.retain(|q| q.key != p.key));
                        on_added.run(());
                    }
                    return;
                }
                match got {
                    Ok(()) => {
                        p.status.set(Status::Done);
                        self.blobs.update_value(|b| {
                            b.remove(&p.key);
                        });
                        on_added.run(());
                    }
                    Err(code) if code == "F-502" => {
                        p.status.set(Status::Waiting);
                        self.drive_refused.set(true);
                        break;
                    }
                    Err(_) if !window().navigator().on_line() => p.status.set(Status::Waiting),
                    Err(_) => p.status.set(Status::Failed),
                }
            }
            self.going.set(false);
        });
    }

    async fn send_one(
        self,
        account: crate::session::Account,
        place: &UploadPlace,
        p: &Picked,
    ) -> Result<(), String> {
        let Ok((supa, s)) = account.server() else {
            return Err("D-503".into());
        };
        let file = self
            .blobs
            .with_value(|b| b.get(&p.key).cloned())
            .ok_or("F-500")?;
        let mime = file.type_();
        let url = supa
            .media_link(&s, place, &p.name, &mime, p.size)
            .await
            .map_err(|c| c.as_str().to_string())?;
        let (status, total) = (p.status, p.size as f64);
        let sent = move |n| status.set(Status::Sending(percent(n, total)));
        let got = send(&url, &file, None, sent, |xhr| {
            self.sending.set_value(Some(xhr.clone()))
        })
        .await;
        self.sending.set_value(None);
        let id = got?;
        let small = p.small.get_untracked();
        let small = small
            .as_deref()
            .and_then(|u| u.split_once("base64,"))
            .map(|(_, b)| b)
            .filter(|b| b.len() < 480_000);
        let seconds = p.seconds.get_untracked();
        // The file is on Drive: a lost answer is asked for again, not sent again. The server
        // gives the same picture for the same file.
        let mut last = String::new();
        for wait in [0, 1500, 4000] {
            if wait > 0 {
                pause(wait).await;
            }
            match supa.media_finish(&s, place, &id, seconds, small).await {
                Ok(()) => return Ok(()),
                Err(c) => last = c.as_str().to_string(),
            }
        }
        Err(last)
    }

    /// Stop the upload: what arrived stays in its album, the rest goes back to step 2.
    pub fn stop(self) {
        self.going.set(false);
        self.run.update_value(|r| *r += 1);
        self.files
            .update(|v| v.retain(|p| p.status.get_untracked() != Status::Done));
        for p in self.files.get_untracked() {
            p.status.set(Status::Waiting);
        }
        if let Some(x) = self.sending.with_value(Clone::clone) {
            let _ = x.abort();
        }
        if self.files.with_untracked(Vec::is_empty) {
            self.step.set(Step::Where);
        } else {
            self.step.set(Step::Check);
        }
    }

    fn try_failed(self) {
        for p in self.files.get_untracked() {
            if p.status.get_untracked() == Status::Failed {
                p.status.set(Status::Waiting);
            }
        }
    }
}

pub(crate) async fn pause(ms: i32) {
    let p = js_sys::Promise::new(&mut |ok, _| {
        let _ = window().set_timeout_with_callback_and_timeout_and_arguments_0(&ok, ms);
    });
    let _ = wasm_bindgen_futures::JsFuture::from(p).await;
}

fn files_of(list: Option<web_sys::FileList>) -> Vec<web_sys::File> {
    list.map(|l| (0..l.length()).filter_map(|i| l.get(i)).collect())
        .unwrap_or_default()
}

#[component]
pub fn UploadMedia(
    uploads: Uploads,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// "2026-12-22": the session offered first is the last one held.
    #[prop(into)]
    today: String,
    on_send: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Review them (P5.03), on the album and session just added to.
    #[prop(optional_no_strip)]
    on_review: Option<Callback<()>>,
    /// Debug pages: this many files held over the drop zone.
    #[prop(optional)]
    over: u32,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let u = uploads;
    let input = NodeRef::<leptos::html::Input>::new();
    let dragging = RwSignal::new((over > 0).then_some(over));

    let num = move |key: &str, args: &[(&'static str, u32)]| {
        let mut a = FluentArgs::new();
        for (k, v) in args {
            a.set(*k, *v);
        }
        t(ui.lang.get(), key, Some(&a))
    };

    // Another album: its last session held is offered, the usual reason to upload tonight.
    let today = StoredValue::new(today);
    Effect::new(move |was: Option<String>| {
        let id = u.album.get();
        if was.is_some_and(|w| w != id) {
            u.no_album.set(false);
            let last = untrack(|| u.chosen()).and_then(|a| {
                today.with_value(|t| {
                    a.sessions
                        .iter()
                        .rfind(|s| s.day.as_deref().is_some_and(|d| d <= t.as_str()))
                        .map(|s| s.id.clone())
                })
            });
            u.session.set(last.unwrap_or_default());
        }
        id
    });

    let ask = Callback::new(move |_: ()| {
        if u.album.with_untracked(String::is_empty) {
            u.no_album.set(true);
            return;
        }
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let picker = move || {
        view! {
            <input type="file" multiple accept=ACCEPT hidden node_ref=input
                on:change=move |_| if let Some(i) = input.get_untracked() {
                    let list = files_of(i.files());
                    // The same file can be picked again later.
                    i.set_value("");
                    u.add(list);
                } />
        }
    };

    // "Embedded Systems, session 2".
    let place = move || {
        let lang = ui.lang.get();
        let a = u.chosen()?;
        let n = a
            .sessions
            .iter()
            .find(|s| s.id == u.session.get())
            .map(|s| s.n);
        Some(match n {
            Some(n) => {
                let mut args = FluentArgs::new();
                args.set("name", a.name);
                args.set("n", n);
                t(lang, "mu-place", Some(&args))
            }
            None => a.name,
        })
    };

    // Step 1.
    let albums = Signal::derive(move || {
        let lang = ui.lang.get();
        u.form.with(|f| match f {
            FormState::Ready(f) => f
                .albums
                .iter()
                .map(|a| {
                    let mut args = FluentArgs::new();
                    args.set("name", a.name.clone());
                    args.set(
                        "kind",
                        t(
                            lang,
                            match a.kind.as_str() {
                                "event" => "mu-event",
                                "competition" => "mu-competition",
                                "trip" => "mu-trip",
                                "folder" => "mu-folder",
                                _ => "mu-workshop",
                            },
                            None,
                        ),
                    );
                    let parent = a
                        .path
                        .len()
                        .checked_sub(2)
                        .map(|at| a.path[at].name.clone());
                    let nested = parent.is_some();
                    args.set("folder", parent.unwrap_or_default());
                    SelectOption {
                        value: a.id.clone(),
                        label: t(
                            lang,
                            if nested {
                                "mu-folder-is"
                            } else {
                                "mu-album-is"
                            },
                            Some(&args),
                        ),
                    }
                })
                .collect(),
            _ => Vec::new(),
        })
    });
    let sessions = Signal::derive(move || {
        let lang = ui.lang.get();
        let Some(a) = u.chosen() else {
            return Vec::new();
        };
        let mut list: Vec<SelectOption> = a
            .sessions
            .iter()
            .map(|s| {
                let mut args = FluentArgs::new();
                args.set("n", s.n);
                let label = match s.day.as_deref().and_then(Day::parse) {
                    Some(d) => {
                        args.set("day", d.short_with_weekday(lang));
                        t(lang, "mu-session-day", Some(&args))
                    }
                    None => t(lang, "md-session", Some(&args)),
                };
                SelectOption {
                    value: s.id.clone(),
                    label,
                }
            })
            .collect();
        if !list.is_empty() {
            list.push(SelectOption {
                value: String::new(),
                label: t(lang, "mu-no-session", None),
            });
        }
        list
    });
    let has_sessions = Memo::new(move |_| sessions.with(|s| !s.is_empty()));
    let who = Signal::derive(move || {
        let lang = ui.lang.get();
        let of_workshop = u.chosen().is_none_or(|a| a.kind == "workshop");
        who_sees(lang, of_workshop)
            .into_iter()
            .map(|(value, label)| SelectOption { value, label })
            .collect::<Vec<_>>()
    });
    let pick_who = Callback::new(move |v: String| {
        if v == PEOPLE {
            u.seen.show(u.seen_by.get_untracked());
        } else {
            u.shared.set(v);
        }
    });
    let seen_names = Signal::derive(move || {
        let people = u.seen_by.get();
        u.shared.with(|v| seen_names(ui.lang.get(), v, &people))
    });
    let team = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut list: Vec<SelectOption> = u.form.with(|f| match f {
            FormState::Ready(f) => f
                .team
                .iter()
                .enumerate()
                .map(|(i, m)| SelectOption {
                    value: m.id.clone(),
                    label: if i == 0 {
                        let mut a = FluentArgs::new();
                        a.set("name", m.name.clone());
                        t(lang, "mu-you", Some(&a))
                    } else {
                        m.name.clone()
                    },
                })
                .collect(),
            _ => Vec::new(),
        });
        if let Some(m) = u.member.get()
            && list.iter().all(|o| o.value != m.id)
        {
            list.push(SelectOption {
                value: m.id,
                label: m.name,
            });
        }
        list.push(SelectOption {
            value: "other".into(),
            label: t(lang, "mu-other", None),
        });
        list
    });
    let album_error = Signal::derive(move || {
        u.no_album
            .get()
            .then(|| t(ui.lang.get(), "mu-no-album", None))
    });
    let form = move || {
        match u.form.get() {
        FormState::Loading => view! {
            <div role="status" aria-label=tr("md-loading")>
                {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        FormState::Error(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <StateBlock icon=Icon::Alert title=t(ui.lang.get(), "mu-error", None)
                    body=t(ui.lang.get(), "server-error", Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any()
        }
        FormState::Ready(_) => view! {
            <div class="mu-form">
                <Select label=tr("mu-album") options=albums value=u.album error=album_error />
                <Show when=move || has_sessions.get()>
                    <Select label=tr("mu-session") options=sessions value=u.session />
                </Show>
                <Select label=tr("mu-who") options=who value=u.shared on_pick=pick_who shown=seen_names />
                <SeenBySheet seen=u.seen title=tr("mu-who") on_save=Callback::new(move |people| {
                    u.seen_by.set(people);
                    u.shared.set(PEOPLE.into());
                }) />
                <Select label=tr("mu-photographer") options=team value=u.photographer />
                <Show when=move || u.photographer.with(|p| p == "other")>
                    <div class="np-find mu-other">
                        <TextField label=tr("mu-other-name") value=u.other.words />
                        <FoundPeople found=Signal::derive(move || u.suggested()) on_pick=Callback::new(move |p| u.suggestion(p)) />
                    </div>
                </Show>
            </div>
        }
        .into_any(),
    }
    };
    let drop_zone = move || {
        let count = move |ev: &web_sys::DragEvent| {
            js_sys::Reflect::get(ev, &"dataTransfer".into())
                .and_then(|d| js_sys::Reflect::get(&d, &"items".into()))
                .and_then(|i| js_sys::Reflect::get(&i, &"length".into()))
                .ok()
                .and_then(|n| n.as_f64())
                .unwrap_or(1.0) as u32
        };
        view! {
            <div class="mu-drop" class:mu-drop-over=move || dragging.get().is_some()
                on:dragover=move |ev: web_sys::DragEvent| { ev.prevent_default(); dragging.set(Some(count(&ev))) }
                on:dragleave=move |ev: web_sys::DragEvent| {
                    // Leaving for one of its own children isn't leaving.
                    let to = ev.related_target().and_then(|x| x.dyn_into::<web_sys::Node>().ok());
                    let inside = ev.current_target()
                        .and_then(|x| x.dyn_into::<web_sys::Node>().ok())
                        .is_some_and(|z| z.contains(to.as_ref()) && to.is_some());
                    if !inside { dragging.set(None) }
                }
                on:drop=move |ev: web_sys::DragEvent| {
                    ev.prevent_default();
                    dragging.set(None);
                    if u.album.with_untracked(String::is_empty) {
                        u.no_album.set(true);
                    } else {
                        u.add(files_of(ev.data_transfer().and_then(|d| d.files())));
                    }
                }>
                <IconView icon=Icon::Upload />
                {move || match dragging.get() {
                    Some(n) => view! { <p class="t-body-strong">{num("mu-drop-n", &[("n", n)])}</p> }.into_any(),
                    None => view! {
                        <p class="t-body-strong">{tr("mu-drop")}</p>
                        <Button label=tr("mu-choose-files") kind=ButtonKind::Secondary on_click=ask />
                    }.into_any(),
                }}
            </div>
        }
    };

    // Steps 2 and 3.
    let state_text = move |s: Status| {
        let lang = ui.lang.get();
        match s {
            Status::Waiting if phone => t(lang, "mu-waiting-tile", None),
            Status::Waiting => t(lang, "mu-waiting", None),
            Status::Sending(n) => format!("{n}%"),
            Status::Done => t(lang, "mu-done", None),
            Status::Failed => t(lang, "mu-failed", None),
        }
    };
    let tile = move |p: Picked| {
        let sending = move || u.step.get() == Step::Sending;
        let name = p.name.clone();
        let picture = move || p.small.get().map(|s| view! { <img src=s alt="" /> });
        let plate = move || p.seconds.get().filter(|_| p.video).map(length);
        if phone {
            return view! {
                <li class="mu-tile" class:mu-dim=move || sending() && p.status.get() == Status::Waiting>
                    <span class="mu-picture" role="img" aria-label=name>{picture}</span>
                    {move || plate().map(|l| view! { <span class="mu-plate mu-length mono">{l}</span> })}
                    {move || sending().then(|| {
                        let s = p.status.get();
                        view! {
                            <span class="mu-plate mu-state t-caption" class:mu-bad=s == Status::Failed>
                                {if s == Status::Done {
                                    view! { <span class="mu-tick" role="img" aria-label=state_text(s)><IconView icon=Icon::Check size=14 /></span> }.into_any()
                                } else {
                                    state_text(s).into_any()
                                }}
                            </span>
                            {match s {
                                Status::Sending(n) if p.video => Some(view! {
                                    <span class="mu-progress" aria-hidden="true"><span style=format!("inline-size: {n}%")></span></span>
                                }),
                                _ => None,
                            }}
                        }
                    })}
                </li>
            }
            .into_any();
        }
        view! {
            <li class="mu-row">
                <span class="mu-picture" aria-hidden="true">{picture}</span>
                <span class="mu-file">
                    <span class="t-body mu-name" dir="ltr">{name}</span>
                    <span class="t-caption mu-size">{move || size_text(ui.lang.get(), p.size, false)}</span>
                </span>
                {move || sending().then(|| {
                    let s = p.status.get();
                    view! {
                        <span class="t-label-regular mu-row-state" class:mu-on=s == Status::Done class:mu-row-bad=s == Status::Failed>
                            {state_text(s)}
                        </span>
                    }
                })}
            </li>
        }
        .into_any()
    };
    let list = move || {
        view! {
            <ul class=if phone { "mu-tiles" } else { "mu-rows" }>
                <For each=move || u.files.get() key=|p| p.key let:p>{tile(p)}</For>
            </ul>
        }
    };
    let bytes = move |f: &dyn Fn(Status, u64) -> u64| {
        u.files
            .with(|v| v.iter().map(|p| f(p.status.get(), p.size)).sum::<u64>())
    };
    let only_pictures = move || u.files.with(|v| v.iter().all(|p| !p.video));
    let total = move || u.files.with(Vec::len) as u32;
    let banner =
        move || {
            let lang = ui.lang.get();
            u.refused
            .get()
            .into_iter()
            .map(|r| {
                let limit = u.form.with(|f| match f {
                    FormState::Ready(f) if r.video => f.videos_limit,
                    FormState::Ready(f) => f.pictures_limit,
                    _ => None,
                });
                let mut a = FluentArgs::new();
                a.set("name", format!("\u{2066}{}\u{2069}", r.name));
                let key = if r.code == "F-413" {
                    a.set("size", size_text(lang, r.size, false));
                    a.set("limit", size_text(lang, limit.unwrap_or_default(), false));
                    if r.video { "mu-big-video" } else { "mu-big-picture" }
                } else {
                    "mu-wrong"
                };
                view! {
                    <p class="form-message form-message-error t-label-regular mu-note" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(lang, key, Some(&a))}</span>
                    </p>
                }
            })
            .collect_view()
        };
    let failed = move || u.count(|s| s == Status::Failed) as u32;
    let done = move || u.count(|s| s == Status::Done) as u32;
    let left = move || u.count(|s| matches!(s, Status::Waiting | Status::Sending(_))) as u32;

    #[derive(Clone, Copy, PartialEq)]
    enum Now {
        Where,
        Check,
        Going,
        Offline,
        Drive,
        Failed,
        Done,
    }
    let now = Memo::new(move |_| match u.step.get() {
        Step::Where => Now::Where,
        Step::Check => Now::Check,
        Step::Sending if left() > 0 && u.drive_refused.get() => Now::Drive,
        Step::Sending if left() > 0 && offline.get() => Now::Offline,
        Step::Sending if left() > 0 => Now::Going,
        Step::Sending if failed() > 0 => Now::Failed,
        Step::Sending => Now::Done,
    });
    let step = move || {
        t(
            ui.lang.get(),
            match now.get() {
                Now::Where => "mu-step-1",
                Now::Check => "mu-step-2",
                Now::Done => "mu-done",
                _ => "mu-step-3",
            },
            None,
        )
    };
    let title = move || {
        let lang = ui.lang.get();
        match now.get() {
            Now::Where => t(lang, "mu-title", None),
            Now::Check => {
                let mut a = FluentArgs::new();
                a.set("n", total());
                a.set("size", size_text(lang, bytes(&|_, s| s), true));
                let key = if only_pictures() {
                    "mu-chosen-pictures"
                } else {
                    "mu-chosen-files"
                };
                t(lang, key, Some(&a))
            }
            Now::Going => num(
                "mu-going",
                &[
                    ("n", (done() + failed() + 1).min(total())),
                    ("total", total()),
                ],
            ),
            Now::Offline => t(lang, "mu-waiting-net", None),
            Now::Drive | Now::Failed => {
                let key = if only_pictures() {
                    "mu-part-pictures"
                } else {
                    "mu-part-files"
                };
                num(key, &[("n", done()), ("total", total())])
            }
            Now::Done => {
                let key = if only_pictures() {
                    "mu-added-pictures"
                } else {
                    "mu-added-files"
                };
                num(key, &[("n", total())])
            }
        }
    };
    let about = move || {
        let lang = ui.lang.get();
        Some(match now.get() {
            Now::Where => return None,
            Now::Check => place()?,
            Now::Going => {
                let sent = bytes(&|s, size| match s {
                    Status::Done => size,
                    Status::Sending(n) => size * n as u64 / 100,
                    _ => 0,
                });
                let all = bytes(&|_, s| s);
                let mut a = FluentArgs::new();
                // "312 of 840 MB": the unit is written once.
                if all >= 1_000_000_000 {
                    a.set(
                        "sent",
                        size_text(lang, sent.max(100_000), sent < 1_000_000_000),
                    );
                } else {
                    a.set("sent", (sent as f64 / 1e6).round().to_string());
                }
                a.set("all", size_text(lang, all, true));
                t(lang, "mu-leave", Some(&a))
            }
            Now::Offline => num(
                if phone {
                    "mu-offline-phone"
                } else {
                    "mu-offline-pc"
                },
                &[("n", left())],
            ),
            Now::Drive => num("mu-drive", &[("n", left())]),
            Now::Failed => num("mu-stopped", &[("n", failed())]),
            Now::Done => {
                let mut a = FluentArgs::new();
                a.set("place", place().unwrap_or_default());
                let key = if u.shared.with(|s| s == "album") {
                    "mu-added-members"
                } else {
                    "mu-added-team"
                };
                t(lang, key, Some(&a))
            }
        })
    };
    let actions = move || {
        let quiet = ButtonKind::Quiet;
        match now.get() {
            Now::Where => {
                let ready = u.form.with(|f| matches!(f, FormState::Ready(_)));
                if !(phone && ready) {
                    return None;
                }
                Some(view! { <Button label=tr("mu-choose") on_click=ask /> }.into_any())
            }
            Now::Check => {
                let label = num("mu-send", &[("n", total())]);
                let send = (total() > 0).then(|| view! { <Button label=label on_click=on_send /> });
                Some(if phone {
                    send.into_any()
                } else {
                    view! { <Button label=tr("mu-more") kind=quiet on_click=ask />{send} }.into_any()
                })
            }
            Now::Going | Now::Offline => Some(view! {
                <Button label=tr("mu-stop") kind=quiet on_click=Callback::new(move |_| u.stop()) />
            }.into_any()),
            Now::Drive => Some(view! { <Button label=tr("me-retry") kind=quiet on_click=on_send /> }.into_any()),
            Now::Failed => Some(view! {
                <Button label=tr("mu-leave-out") kind=quiet on_click=Callback::new(move |_| {
                    u.files.update(|v| v.retain(|p| p.status.get_untracked() != Status::Failed));
                    if u.files.with_untracked(Vec::is_empty) { u.again() }
                }) />
                <Button label=num("mu-try", &[("n", failed())])
                    on_click=Callback::new(move |_| { u.try_failed(); on_send.run(()) }) />
            }.into_any()),
            Now::Done => Some(view! {
                <Button label=tr("mu-again") kind=ButtonKind::Secondary on_click=Callback::new(move |_| u.again()) />
                {on_review.map(|go| view! { <Button label=tr("mu-review") on_click=go /> })}
            }.into_any()),
        }
    };
    let back = Callback::new(move |_: ()| {
        // From step 2 one step back, the files kept; while sending, the page is left.
        if now.get_untracked() == Now::Check {
            u.refused.set(Vec::new());
            u.step.set(Step::Where);
        } else {
            on_back.run(());
        }
    });
    let heading = move || {
        if phone {
            view! { <h1 class="t-large-title mu-title">{title}</h1> }.into_any()
        } else {
            view! { <h1 class="t-title mu-title">{title}</h1> }.into_any()
        }
    };
    view! {
        <div class="mu" class:mu-phone=phone>
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
            </nav>
            {picker()}
            <p class="t-label mu-step">{step}</p>
            {heading()}
            {move || (now.get() == Now::Check).then(banner)}
            {move || about().map(|a| view! { <p class="t-body mu-about" role="status">{a}</p> })}
            {move || match u.step.get() {
                Step::Where => view! {
                    {form}
                    {move || (!phone && u.form.with(|f| matches!(f, FormState::Ready(_)))).then(drop_zone)}
                }.into_any(),
                Step::Check => view! {
                    {list()}
                    {phone.then(|| view! {
                        <span class="mu-more"><Button label=tr("mu-more") kind=ButtonKind::Quiet on_click=ask /></span>
                    })}
                }.into_any(),
                Step::Sending => list().into_any(),
            }}
            {move || actions().map(|a| view! { <div class=if phone { "mu-bar" } else { "mu-actions" }>{a}</div> })}
        </div>
    }
}

/// Debug pages: `#upload-{where,noalbum,team,other,typing,over,check,big,wrong,going,video,failed,
/// drive,offline,done,member,loading,error}`.
#[cfg(debug_assertions)]
#[component]
pub fn UploadPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let u = Uploads::new();
    let form: UploadForm = serde_json::from_value(serde_json::json!({
        "albums": [
            { "id": "e", "kind": "workshop", "name": "Embedded Systems", "sessions": [
                { "id": "s1", "n": 1, "day": "2026-12-04" },
                { "id": "s2", "n": 2, "day": "2026-12-06" },
                { "id": "s3", "n": 3, "day": "2026-12-10" }
            ] },
            { "id": "r", "kind": "competition", "name": "Roboko 2026" }
        ],
        "team": [ { "id": "me", "name": "Rania Saidi" }, { "id": "n", "name": "Nour Hamidi" },
            { "id": "y", "name": "Yacine Ouali" }, { "id": "m", "name": "Meriem Talbi" } ],
        "names": [ "Karim T.", "Salim" ],
        "videos_limit": 1_000_000_000u64
    }))
    .unwrap_or_default();
    u.form.set(match state.as_str() {
        "loading" => FormState::Loading,
        "error" => FormState::Error("D-503".into()),
        _ => FormState::Ready(form),
    });
    u.photographer.set(
        if matches!(state.as_str(), "other" | "typing") {
            "other"
        } else {
            "me"
        }
        .into(),
    );
    if state == "typing" {
        let arabic = ui.lang.get_untracked() == Lang::Ar;
        u.other.words.set(if arabic { "كري" } else { "kar" }.into());
        u.other.found.set(vec![FoundPerson {
            id: "k".into(),
            name: if arabic {
                "كريم زياني"
            } else {
                "Karim Ziani"
            }
            .into(),
            username: Some("karim.z".into()),
            ..Default::default()
        }]);
        if arabic {
            u.form.update(|f| {
                if let FormState::Ready(f) = f {
                    f.names = vec!["كريم ت.".into()];
                }
            });
        }
    }
    if state == "noalbum" {
        u.no_album.set(true);
    } else {
        u.album.set("e".into());
        u.session.set("s2".into());
    }
    if state == "done" {
        u.shared.set("media".into());
    }
    if matches!(state.as_str(), "people" | "peoplechosen") {
        let people = if ui.lang.get_untracked() == Lang::Ar {
            [("n", "نور حداد"), ("r", "رانيا سعيدي")]
        } else {
            [("n", "Nour Haddad"), ("r", "Rania Saidi")]
        }
        .map(|(id, name)| Named {
            id: id.into(),
            name: name.into(),
        })
        .to_vec();
        if state == "people" {
            u.seen.show(people);
        } else {
            u.shared.set(PEOPLE.into());
            u.seen_by.set(people);
        }
    }
    let where_ = matches!(
        state.as_str(),
        "where"
            | "noalbum"
            | "other"
            | "typing"
            | "people"
            | "peoplechosen"
            | "over"
            | "loading"
            | "error"
    );
    let wide = pc.get_untracked();
    if !where_ {
        const PICTURES: [&[u8]; 8] = [
            include_bytes!("../../assets/debug-media/02.jpg"),
            include_bytes!("../../assets/debug-media/06.jpg"),
            include_bytes!("../../assets/debug-media/03.jpg"),
            include_bytes!("../../assets/debug-media/09.jpg"),
            include_bytes!("../../assets/debug-media/01.jpg"),
            include_bytes!("../../assets/debug-media/21.jpg"),
            include_bytes!("../../assets/debug-media/11.jpg"),
            include_bytes!("../../assets/debug-media/05.jpg"),
        ];
        let list: Vec<(String, u64, bool)> = if wide {
            [
                ("IMG_4377.jpg", 41),
                ("IMG_4378.jpg", 38),
                ("IMG_4381.jpg", 44),
                ("IMG_4385.jpg", 39),
                ("IMG_4390.heic", 27),
                ("IMG_4392.jpg", 40),
                ("VID_4401.mp4", 186),
            ]
            .into_iter()
            .map(|(n, s)| (n.to_string(), s * 100_000, n.ends_with("mp4")))
            .collect()
        } else {
            let n = if matches!(state.as_str(), "big" | "wrong") {
                11
            } else {
                12
            };
            (0..n)
                .map(|i| {
                    let video = state == "video" && i == 4;
                    (
                        format!("IMG_{i}.{}", if video { "mov" } else { "jpg" }),
                        if state == "video" {
                            70_000_000
                        } else {
                            4_000_000
                        },
                        video,
                    )
                })
                .collect()
        };
        let (landed, part) = match (state.as_str(), wide) {
            ("going" | "video" | "drive" | "offline", true) => (3, 61),
            ("going" | "video" | "drive" | "offline", false) => (4, 62),
            _ => (99, 0),
        };
        let bad: &[usize] = match (state.as_str(), wide) {
            ("failed", true) => &[3, 5],
            ("failed", false) => &[5, 7, 10],
            _ => &[],
        };
        u.files.set(
            list.into_iter()
                .enumerate()
                .map(|(i, (name, size, video))| Picked {
                    key: i as u32,
                    name,
                    size,
                    video,
                    status: RwSignal::new(if bad.contains(&i) {
                        Status::Failed
                    } else if i < landed {
                        Status::Done
                    } else if i == landed {
                        Status::Sending(part)
                    } else {
                        Status::Waiting
                    }),
                    small: RwSignal::new(crate::screens::public_profile::bytes_url(
                        PICTURES[i % 8],
                    )),
                    seconds: RwSignal::new(video.then_some(276)),
                    tried: RwSignal::new(true),
                })
                .collect(),
        );
        if state == "big" {
            u.refused.set(vec![Refused {
                name: "IMG_5520.mov".into(),
                size: 2_100_000_000,
                video: true,
                code: "F-413",
            }]);
        }
        if state == "wrong" {
            u.refused.set(vec![Refused {
                name: "notes.docx".into(),
                size: 1000,
                video: false,
                code: "F-415",
            }]);
        }
        u.drive_refused.set(state == "drive");
        u.step
            .set(if matches!(state.as_str(), "check" | "big" | "wrong") {
                Step::Check
            } else {
                Step::Sending
            });
    }
    let _ = ui;
    let nothing = Callback::new(|_| ());
    let offline = state == "offline";
    let over = if state == "over" { 7 } else { 0 };
    let screen = move |phone: bool| {
        view! {
            <UploadMedia uploads=u phone=phone offline=offline today="2026-12-07" on_send=nothing
                on_retry=nothing on_back=nothing on_review=Some(nothing) over=over />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("media")>{screen(false)}</PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn sizes_read_as_on_a_phone() {
        assert_eq!(size_text(Lang::En, 4_100_000, false), "4.1 MB");
        assert_eq!(size_text(Lang::En, 48_300_000, true), "48 MB");
        assert_eq!(size_text(Lang::En, 2_100_000_000, false), "2.1 GB");
        assert_eq!(size_text(Lang::En, 1_000_000_000, false), "1 GB");
        assert_eq!(size_text(Lang::Fr, 4_100_000, false), "4,1 Mo");
    }

    #[test]
    fn what_can_be_added() {
        let f = UploadForm {
            videos_limit: Some(1_000_000_000),
            ..Default::default()
        };
        assert_eq!(refusal(&f, "a.HEIC", 9_000_000_000), Ok(false));
        assert_eq!(refusal(&f, "a.mov", 1_000_000_001), Err("F-413"));
        assert_eq!(refusal(&f, "notes.docx", 10), Err("F-415"));
    }

    #[test]
    fn arabic_counts_agree() {
        let say = |n: u32| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            plain(t(Lang::Ar, "mu-added-pictures", Some(&a)))
        };
        assert_eq!(say(12), "أُضيفت 12 صورة");
        assert_eq!(say(2), "أُضيفت صورتان");
    }
}
